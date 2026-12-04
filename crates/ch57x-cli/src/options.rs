use std::ffi::OsString;
use std::num::ParseIntError;

use clap::{Args, Parser, Subcommand};

use ch57x_lib::consts::VENDOR_ID;
use ch57x_lib::device::DeviceFilter;

// ── Root CLI struct ───────────────────────────────────────────────────────────

#[derive(Parser)]
#[command(version, about)]
pub struct Options {
    #[command(subcommand)]
    pub command: Command,

    #[clap(flatten)]
    pub devel: DevelOptions,
}

// ── Developer / device-filter options ────────────────────────────────────────

#[derive(Args, Clone, Debug, Default)]
#[clap(next_help_heading = "Internal options (use with caution)")]
pub struct DevelOptions {
    #[arg(long, default_value_t = VENDOR_ID, value_parser = hex_or_decimal)]
    pub vendor_id: u16,

    #[arg(long, value_parser = hex_or_decimal)]
    pub product_id: Option<u16>,

    /// USB address in bus:address format (e.g. 1:3). Needed when multiple
    /// compatible devices are connected at once.
    #[arg(long, value_parser = parse_address)]
    pub address: Option<(String, u8)>,

    #[arg(long)]
    pub endpoint_address: Option<u8>,

    #[arg(long)]
    pub interface_number: Option<u8>,
}

impl From<DevelOptions> for DeviceFilter {
    fn from(d: DevelOptions) -> Self {
        DeviceFilter {
            vendor_id: d.vendor_id,
            product_id: d.product_id,
            address: d.address,
            endpoint_address: d.endpoint_address,
            interface_number: d.interface_number,
        }
    }
}

// ── Sub-commands ──────────────────────────────────────────────────────────────

#[derive(Subcommand)]
pub enum Command {
    /// Show supported keys, modifiers, and media codes
    ShowKeys,

    /// Validate a key-mapping config file (reads from stdin if no path given)
    Validate(ConfigParams),

    /// Upload a key-mapping config file to the device
    Upload(ConfigParams),

    /// Set the LED backlight mode
    Led(LedCommand),

    /// Interactively bind a single key without a config file
    Bind(BindArgs),
}

// ── Per-command argument structs ──────────────────────────────────────────────

#[derive(Args)]
pub struct ConfigParams {
    /// Path to the config file. If omitted, reads from stdin.
    pub config_path: Option<OsString>,
}

#[derive(Args)]
pub struct LedCommand {
    #[arg(num_args = 0.., allow_hyphen_values = true)]
    pub args: Vec<String>,
}

#[derive(Args)]
pub struct BindArgs {
    /// Layer index to bind to (0-based).
    #[arg(long, short, default_value_t = 0)]
    pub layer: u8,
}

// ── Helpers ───────────────────────────────────────────────────────────────────

pub fn hex_or_decimal(s: &str) -> Result<u16, ParseIntError> {
    if s.to_ascii_lowercase().starts_with("0x") {
        u16::from_str_radix(&s[2..], 16)
    } else {
        #[allow(clippy::from_str_radix_10)]
        u16::from_str_radix(s, 10)
    }
}

fn parse_address(s: &str) -> Result<(String, u8), String> {
    let (bus, addr) = s
        .split_once(':')
        .ok_or_else(|| "invalid format: expected bus:address (e.g. 1:3)".to_string())?;
    let addr = addr.parse().map_err(|e: ParseIntError| e.to_string())?;
    Ok((bus.to_string(), addr))
}
