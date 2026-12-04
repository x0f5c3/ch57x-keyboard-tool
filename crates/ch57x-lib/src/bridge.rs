use anyhow::Result;
use nusb::hotplug::HotplugEvent;
use nusb::DeviceInfo;
use serde::Serialize;
use strum::IntoEnumIterator as _;
use tokio_stream::{Stream, StreamExt};

use crate::api_types::{ConfigData, ValidationSummary};
use crate::config::Config;
use crate::consts::{PRODUCT_IDS, VENDOR_ID};
use crate::device::{self, DeviceFilter};
use crate::keyboard::{
    find_keyboard_definition, MediaCode, Modifier, MouseButton, MouseModifier, WellKnownCode,
};

// ── Detected device ───────────────────────────────────────────────────────────

/// A CH57x device found on the USB bus, enriched with its default layout.
#[derive(Clone, Debug, Serialize, specta::Type)]
pub struct DetectedDevice {
    pub vendor_id: u16,
    pub product_id: u16,
    pub bus: String,
    pub address: u8,
    /// Default layout for this keyboard model (rows × columns × knobs).
    pub rows: u8,
    pub columns: u8,
    pub knobs: u8,
}

fn device_to_detected(info: &DeviceInfo) -> Option<DetectedDevice> {
    if info.vendor_id() != VENDOR_ID || !PRODUCT_IDS.contains(&info.product_id()) {
        return None;
    }
    let def = find_keyboard_definition(info.product_id())?;
    Some(DetectedDevice {
        vendor_id: info.vendor_id(),
        product_id: info.product_id(),
        bus: info.bus_id().to_string(),
        address: info.device_address(),
        rows: def.default_rows,
        columns: def.default_columns,
        knobs: def.default_knobs,
    })
}

pub async fn detect_devices() -> Vec<DetectedDevice> {
    let Ok(devices) = nusb::list_devices().await else {
        return vec![];
    };
    devices.filter_map(|d| device_to_detected(&d)).collect()
}

pub fn listen_for_devices() -> Result<impl Stream<Item = DetectedDevice>> {
    Ok(nusb::watch_devices()?.filter_map(|event| match event {
        HotplugEvent::Connected(d) => device_to_detected(&d),
        HotplugEvent::Disconnected(_) => None,
    }))
}

// ── Available keys ────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Serialize, specta::Type)]
pub struct AvailableKeys {
    pub keys: Vec<String>,
    pub modifiers: Vec<String>,
    pub media: Vec<String>,
    pub mouse_buttons: Vec<String>,
    pub mouse_modifiers: Vec<String>,
}

pub fn available_keys() -> AvailableKeys {
    AvailableKeys {
        keys: WellKnownCode::iter().map(|k| k.to_string()).collect(),
        modifiers: Modifier::iter().map(|m| m.to_string()).collect(),
        media: MediaCode::iter().map(|m| m.to_string()).collect(),
        mouse_buttons: MouseButton::iter().map(|b| b.to_string()).collect(),
        mouse_modifiers: MouseModifier::iter().map(|m| m.to_string()).collect(),
    }
}

// ── Supported layouts ─────────────────────────────────────────────────────────

#[derive(Clone, Debug, Serialize, specta::Type)]
pub struct KeyboardLayoutInfo {
    pub name: String,
    pub rows: u8,
    pub columns: u8,
    pub knobs: u8,
    pub description: String,
}

pub fn supported_layouts() -> Vec<KeyboardLayoutInfo> {
    vec![
        KeyboardLayoutInfo {
            name: "3×4 with 2 knobs (Bluetooth)".to_string(),
            rows: 3,
            columns: 4,
            knobs: 2,
            description: "Most common Bluetooth model with two rotary encoders".to_string(),
        },
        KeyboardLayoutInfo {
            name: "3×3 with 2 knobs".to_string(),
            rows: 3,
            columns: 3,
            knobs: 2,
            description: "Compact grid with dual knobs".to_string(),
        },
        KeyboardLayoutInfo {
            name: "3×2 with 1 knob".to_string(),
            rows: 2,
            columns: 3,
            knobs: 1,
            description: "Six-key layout with a single encoder".to_string(),
        },
        KeyboardLayoutInfo {
            name: "3×1 with 1 knob".to_string(),
            rows: 1,
            columns: 3,
            knobs: 1,
            description: "Three keys plus knob (limited modifiers after first chord)".to_string(),
        },
        KeyboardLayoutInfo {
            name: "4×1 without knobs".to_string(),
            rows: 1,
            columns: 4,
            knobs: 0,
            description: "Straight row of four keys".to_string(),
        },
    ]
}

pub fn example_config() -> String {
    include_str!("../../../example-mapping.toml").to_string()
}

// ── Config operations ─────────────────────────────────────────────────────────

pub fn validate_config(config_data: ConfigData) -> Result<ValidationSummary> {
    let buttons = config_data.rows * config_data.columns;
    let knobs = config_data.knobs;
    let config = Config::try_from(config_data)?;
    let layers = config.render()?;
    Ok(ValidationSummary {
        layers: layers.len() as u32,
        buttons,
        knobs,
    })
}

/// Upload a config from the GUI. Uses default device filter (no special options).
pub async fn upload_config(config_data: ConfigData, filter: Option<DeviceFilter>) -> Result<()> {
    let filter = filter.unwrap_or_default();
    let config = Config::try_from(config_data)?;
    device::upload_config(config, &filter).await
}
