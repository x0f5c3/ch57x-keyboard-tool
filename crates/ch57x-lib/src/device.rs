/// Low-level USB device interaction shared by both CLI and Tauri GUI.
use anyhow::{anyhow, Context as _, Result};
use indoc::indoc;
use itertools::Itertools as _;
use log::debug;
use nusb::transfer::{Interrupt, Out};
use nusb::Interface;

use crate::config::Config;
use crate::consts::{PRODUCT_IDS, VENDOR_ID};
use crate::keyboard::{find_keyboard_definition, Key, Keyboard, KnobAction};

// ── Device filter ─────────────────────────────────────────────────────────────

/// Connection parameters for finding and opening a CH57x keyboard.
/// Used by both the CLI (which fills this from clap arguments) and the GUI
/// (which uses `Default`).
#[derive(Debug, Clone)]
pub struct DeviceFilter {
    pub vendor_id: u16,
    pub product_id: Option<u16>,
    pub address: Option<(String, u8)>,
    pub endpoint_address: Option<u8>,
    pub interface_number: Option<u8>,
}

impl Default for DeviceFilter {
    fn default() -> Self {
        Self {
            vendor_id: VENDOR_ID,
            product_id: None,
            address: None,
            endpoint_address: None,
            interface_number: None,
        }
    }
}

// ── Device discovery ──────────────────────────────────────────────────────────

/// Find a single CH57x device matching the filter.
///
/// Returns an error if zero or more-than-one devices match (when no address is
/// given to disambiguate).
pub async fn find_device(filter: &DeviceFilter) -> Result<nusb::DeviceInfo> {
    let devices = nusb::list_devices().await?;

    let mut found = vec![];
    for device in devices {
        debug!(
            "Bus {:03} Device {:03} ID {:04x}:{:04x}",
            device.bus_id(),
            device.device_address(),
            device.vendor_id(),
            device.product_id()
        );
        if device.vendor_id() == filter.vendor_id
            && match filter.product_id {
                Some(pid) => pid == device.product_id(),
                None => PRODUCT_IDS.contains(&device.product_id()),
            }
        {
            found.push(device);
        }
    }

    match found.len() {
        0 => Err(anyhow!(
            "CH57x keyboard not found. Use --vendor-id and --product-id to override."
        )),
        1 => Ok(found.pop().unwrap()),
        _ => {
            let addresses: Vec<_> = found
                .iter()
                .map(|d| (d.bus_id().to_string(), d.device_address()))
                .collect();

            if let Some(addr) = &filter.address {
                if let Some(dev) = found
                    .into_iter()
                    .find(|d| &(d.bus_id().to_string(), d.device_address()) == addr)
                {
                    return Ok(dev);
                }
            }

            Err(anyhow!(
                indoc! {"
                    Several compatible devices found.
                    This keyboard model has no serial number; specify USB address with --address.

                    Addresses:
                    {}
                "},
                addresses
                    .iter()
                    .map(|(bus, addr)| format!("{bus}:{addr}"))
                    .join("\n")
            ))
        }
    }
}

// ── Device opening ────────────────────────────────────────────────────────────

/// Open a CH57x device, claim the appropriate HID interface, and send the
/// initialization handshake.
///
/// Returns `(interface, endpoint_address, product_id)`.
pub async fn open_device(filter: &DeviceFilter) -> Result<(Interface, u8, u16)> {
    let device_info = find_device(filter).await?;
    let product_id = device_info.product_id();

    let device = device_info.open().await.context("open USB device")?;

    let def = find_keyboard_definition(product_id).ok_or_else(|| anyhow!("unsupported device"))?;
    let preferred_ep = (def.preferred_endpoint)();
    let target_ep = filter.endpoint_address.unwrap_or(preferred_ep);

    let mut configs = device.configurations();
    let config = configs
        .next()
        .ok_or_else(|| anyhow!("no USB configurations found"))?;

    let iface_nums: Vec<u8> = match filter.interface_number {
        Some(n) => vec![n],
        None => config.interfaces().map(|i| i.interface_number()).collect(),
    };

    let mut iface_to_claim = None;
    'outer: for iface_num in iface_nums {
        debug!("probing interface {iface_num}");
        let iface = config
            .interfaces()
            .find(|i| i.interface_number() == iface_num)
            .unwrap();
        for alt in iface.alt_settings() {
            if alt.class() == 0x03
                && alt.subclass() == 0x00
                && alt.protocol() == 0x00
                && alt.endpoints().any(|ep| {
                    ep.address() == target_ep
                        && ep.transfer_type() == nusb::descriptors::TransferType::Interrupt
                })
            {
                iface_to_claim = Some(iface_num);
                break 'outer;
            }
        }
    }

    let iface_num = iface_to_claim.ok_or_else(|| {
        anyhow!("no valid interface/endpoint found for address 0x{target_ep:02x}")
    })?;
    let interface = device
        .claim_interface(iface_num)
        .await
        .context("claim interface")?;

    // Send init handshake to put the device in programming mode.
    send_to_device(&interface, target_ep, &[0u8; 64]).await?;

    Ok((interface, target_ep, product_id))
}

// ── Data transfer ─────────────────────────────────────────────────────────────

/// Write `output` to the device in 64-byte HID packets.
pub async fn send_to_device(interface: &Interface, endpoint_addr: u8, output: &[u8]) -> Result<()> {
    let mut ep = interface.endpoint::<Interrupt, Out>(endpoint_addr)?;
    for chunk in output.chunks(64) {
        debug!("send: {:02x?}", chunk);
        let mut buf = vec![0u8; 64];
        buf[..chunk.len()].copy_from_slice(chunk);
        ep.submit(buf.into());
        ep.next_complete().await.into_result()?;
    }
    Ok(())
}

// ── Driver instantiation ──────────────────────────────────────────────────────

/// Create the protocol driver for the given product ID.
pub fn create_driver(product_id: u16, buttons: u8, knobs: u8) -> Result<Box<dyn Keyboard + Send>> {
    let def = find_keyboard_definition(product_id).ok_or_else(|| anyhow!("unsupported device"))?;
    (def.constructor)(buttons, knobs)
}

// ── High-level operations ─────────────────────────────────────────────────────

/// Upload a full `Config` to the connected device.
pub async fn upload_config(config: Config, filter: &DeviceFilter) -> Result<()> {
    let (buttons, knobs) = (config.rows * config.columns, config.knobs);
    let layers = config.render().context("render mapping config")?;

    let (interface, endpoint, product_id) = open_device(filter).await?;
    let keyboard = create_driver(product_id, buttons, knobs)?;

    let mut output = Vec::new();

    for (layer_idx, layer) in layers.iter().enumerate() {
        for (btn_idx, macro_) in layer.buttons.iter().enumerate() {
            if let Some(macro_) = macro_ {
                keyboard
                    .bind_key(
                        layer_idx as u8,
                        Key::Button(btn_idx as u8),
                        macro_,
                        &mut output,
                    )
                    .context("bind button key")?;
            }
        }
        for (knob_idx, knob) in layer.knobs.iter().enumerate() {
            let ki = knob_idx as u8;
            if let Some(m) = &knob.ccw {
                keyboard.bind_key(
                    layer_idx as u8,
                    Key::Knob(ki, KnobAction::RotateCCW),
                    m,
                    &mut output,
                )?;
            }
            if let Some(m) = &knob.press {
                keyboard.bind_key(
                    layer_idx as u8,
                    Key::Knob(ki, KnobAction::Press),
                    m,
                    &mut output,
                )?;
            }
            if let Some(m) = &knob.cw {
                keyboard.bind_key(
                    layer_idx as u8,
                    Key::Knob(ki, KnobAction::RotateCW),
                    m,
                    &mut output,
                )?;
            }
        }
    }

    send_to_device(&interface, endpoint, &output).await
}

/// Send an LED configuration command to the device.
pub async fn set_led(led_args: &mut Vec<String>, filter: &DeviceFilter) -> Result<()> {
    let (interface, endpoint, product_id) = open_device(filter).await?;
    let mut keyboard = create_driver(product_id, 0, 0)?;
    let mut output = Vec::new();
    led_args.insert(0, "led".to_string());
    keyboard.set_led(led_args, &mut output)?;
    send_to_device(&interface, endpoint, &output).await
}
