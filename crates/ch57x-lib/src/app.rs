use std::io::{BufReader, Read, StdinLock};

use anyhow::{anyhow, Result};
use indoc::indoc;
use itertools::Itertools;
use log::debug;
use nusb::transfer::{Interrupt, Out};
use nusb::Interface;

use anyhow::Context as _;
use clap::Parser as _;
use strum::EnumMessage as _;
use strum::IntoEnumIterator as _;

use crate::config::Config;
use crate::consts::PRODUCT_IDS;
use crate::keyboard::{
    find_keyboard_definition, Key, Keyboard, KnobAction, MediaCode, Modifier, WellKnownCode,
};
use crate::options::{Command, ConfigParams, DevelOptions, LedCommand, Options};

pub fn run_cli() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_ansi(true)
        .pretty()
        .with_timer(tracing_subscriber::fmt::time::LocalTime::rfc_3339())
        .with_file(true)
        .with_target(true)
        .try_init()
        .map_err(|e| anyhow::anyhow!("failed to initialize tracing: {}", e))?;

    let options = Options::parse();
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    rt.block_on(execute(options))
}

pub async fn execute(options: Options) -> Result<()> {
    match options.command {
        Command::ShowKeys => show_keys(),

        Command::Validate(params) => {
            let config: Config = load_config(&params).context("load mapping config")?;
            validate_config(config)
        }

        Command::Upload(params) => {
            let config: Config = load_config(&params).context("load mapping config")?;
            upload_config(config, &options.devel_options).await
        }

        Command::Led(LedCommand { mut args }) => set_led(&mut args, &options.devel_options).await,
    }
}

pub fn show_keys() -> Result<()> {
    println!("Modifiers: ");
    for m in Modifier::iter() {
        println!(" - {}", m.get_serializations().iter().join(" / "));
    }

    println!();
    println!("Keys:");
    for c in WellKnownCode::iter() {
        println!(" - {c}");
    }

    println!();
    println!("Custom key syntax (use decimal code): <110>");

    println!();
    println!("Media keys:");
    for c in MediaCode::iter() {
        println!(" - {}", c.get_serializations().iter().join(" / "));
    }

    println!();
    println!("Mouse actions:");
    println!(" - wheel(-100)");
    println!(" - click(left+right)");
    println!(" - move(5,0)");
    println!(" - drag(left+right,0,5)");
    Ok(())
}

pub fn validate_config(config: Config) -> Result<()> {
    let _ = config.render().context("render mappings config")?;
    println!("config is valid 👌");
    Ok(())
}

pub async fn upload_config(config: Config, devel_options: &DevelOptions) -> Result<()> {
    let (buttons, knobs) = (config.rows * config.columns, config.knobs);
    let layers = config.render().context("render mapping config")?;

    let (interface, endpoint, id_product) = open_device(devel_options).await?;
    let keyboard = create_driver(id_product, buttons, knobs)?;

    let mut output = Vec::new();

    // Apply keyboard mapping.
    for (layer_idx, layer) in layers.iter().enumerate() {
        for (button_idx, macro_) in layer.buttons.iter().enumerate() {
            if let Some(macro_) = macro_ {
                keyboard
                    .bind_key(
                        layer_idx as u8,
                        Key::Button(button_idx as u8),
                        macro_,
                        &mut output,
                    )
                    .context("bind key")?;
            }
        }

        for (knob_idx, knob) in layer.knobs.iter().enumerate() {
            if let Some(macro_) = &knob.ccw {
                keyboard.bind_key(
                    layer_idx as u8,
                    Key::Knob(knob_idx as u8, KnobAction::RotateCCW),
                    macro_,
                    &mut output,
                )?;
            }
            if let Some(macro_) = &knob.press {
                keyboard.bind_key(
                    layer_idx as u8,
                    Key::Knob(knob_idx as u8, KnobAction::Press),
                    macro_,
                    &mut output,
                )?;
            }
            if let Some(macro_) = &knob.cw {
                keyboard.bind_key(
                    layer_idx as u8,
                    Key::Knob(knob_idx as u8, KnobAction::RotateCW),
                    macro_,
                    &mut output,
                )?;
            }
        }
    }

    // Send all accumulated data to device
    send_to_device(&interface, endpoint, &output).await?;
    Ok(())
}

pub async fn set_led(args: &mut Vec<String>, devel_options: &DevelOptions) -> Result<()> {
    let (interface, endpoint, id_product) = open_device(devel_options).await?;
    // TODO: fix this dirty hack
    let mut keyboard = create_driver(id_product, 0, 0)?;
    let mut output = Vec::new();

    args.insert(0, "led".to_string());
    keyboard.set_led(args, &mut output)?;
    send_to_device(&interface, endpoint, &output).await?;
    Ok(())
}

fn load_config(params: &ConfigParams) -> Result<Config> {
    // Load and validate mapping.
    let mut stdin_reader: BufReader<StdinLock<'static>>;
    let mut file_reader: BufReader<std::fs::File>;
    let reader: &mut dyn Read = match &params.config_path {
        Some(path) => {
            let file = std::fs::File::open(path).context("open config file")?;
            file_reader = BufReader::new(file);
            &mut file_reader
        }
        None => {
            stdin_reader = BufReader::new(std::io::stdin().lock());
            &mut stdin_reader
        }
    };
    let mut content = String::new();
    reader.read_to_string(&mut content)?;
    Ok(toml::from_str(&content)?)
}

async fn send_to_device(interface: &Interface, endpoint_addr: u8, output: &[u8]) -> Result<()> {
    let mut ep = interface.endpoint::<Interrupt, Out>(endpoint_addr)?;
    // Process output buffer in 64-byte chunks
    for chunk in output.chunks(64) {
        debug!("send: {:02x?}", chunk);
        let mut buf = vec![0; 64];
        buf[..chunk.len()].copy_from_slice(chunk);

        ep.submit(buf.into());
        let completion = ep.next_complete().await;
        completion.into_result()?;
    }
    Ok(())
}

async fn open_device(devel_options: &DevelOptions) -> Result<(Interface, u8, u16)> {
    let device_info = find_device(devel_options).await?;
    let product_id = device_info.product_id();

    let device = device_info.open().await.context("open USB device")?;

    let def = find_keyboard_definition(product_id).ok_or_else(|| anyhow!("unsupported device"))?;
    let preferred_endpoint = (def.preferred_endpoint)();

    let target_endpoint_addr = devel_options.endpoint_address.unwrap_or(preferred_endpoint);

    let mut configs = device.configurations();
    let config = configs
        .next()
        .ok_or_else(|| anyhow!("no configurations found"))?;

    let mut interface_to_claim = None;
    let interface_nums: Vec<u8> = match devel_options.interface_number {
        Some(iface_num) => vec![iface_num],
        None => config
            .interfaces()
            .map(|iface| iface.interface_number())
            .collect(),
    };

    for iface_num in interface_nums {
        debug!("Probing interface {iface_num}");
        let iface = config
            .interfaces()
            .find(|i| i.interface_number() == iface_num)
            .unwrap();

        for alt in iface.alt_settings() {
            if alt.class() == 0x03 && alt.subclass() == 0x00 && alt.protocol() == 0x00 {
                if let Some(ep) = alt.endpoints().find(|ep| {
                    ep.address() == target_endpoint_addr
                        && ep.transfer_type() == nusb::descriptors::TransferType::Interrupt
                }) {
                    debug!("Found endpoint {:?}", ep);
                    interface_to_claim = Some(iface_num);
                    break;
                }
            }
        }
        if interface_to_claim.is_some() {
            break;
        }
    }

    let iface_num = interface_to_claim
        .ok_or_else(|| anyhow!("No valid interface/endpoint combination found!"))?;
    let interface = device
        .claim_interface(iface_num)
        .await
        .context("claim interface")?;

    // Initialize device.
    send_to_device(&interface, target_endpoint_addr, &[0u8; 64]).await?;

    Ok((interface, target_endpoint_addr, product_id))
}

fn create_driver(id_product: u16, buttons: u8, knobs: u8) -> Result<Box<dyn Keyboard + Send>> {
    let def = find_keyboard_definition(id_product).ok_or_else(|| anyhow!("unsupported device"))?;
    (def.constructor)(buttons, knobs)
}

async fn find_device(devel_options: &DevelOptions) -> Result<nusb::DeviceInfo> {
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
        let product_id = device.product_id();
        if device.vendor_id() == devel_options.vendor_id
            && match devel_options.product_id {
                Some(prod_id) => prod_id == product_id,
                None => PRODUCT_IDS.contains(&product_id),
            }
        {
            found.push(device);
        }
    }

    match found.len() {
        0 => Err(anyhow!(
            "CH57x keyboard device not found. Use --vendor-id and --product-id to override settings."
        )),
        1 => Ok(found.pop().unwrap()),
        _ => {
            let mut addresses = vec![];
            for device in found {
                let address = (device.bus_id().to_string(), device.device_address());
                if devel_options.address.as_ref() == Some(&address) {
                    return Ok(device);
                }

                addresses.push(address);
            }

            Err(anyhow!(
                indoc! {"
                Several compatible devices are found.
                Unfortunately, this model of keyboard doesn't have serial number.
                So specify USB address using --address option.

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
