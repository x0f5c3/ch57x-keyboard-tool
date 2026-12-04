use std::ffi::OsString;
use std::num::ParseIntError;

use crate::consts::VENDOR_ID;
use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
pub struct Options {
    #[command(subcommand)]
    pub command: Command,

    #[clap(flatten)]
    pub devel_options: DevelOptions,
}

#[derive(Args, Clone, Debug)]
#[clap(version, next_help_heading = "Internal options (use with caution)")]
pub struct DevelOptions {
    #[arg(long, default_value_t=VENDOR_ID, value_parser=hex_or_decimal)]
    pub vendor_id: u16,

    #[arg(long, value_parser=hex_or_decimal)]
    pub product_id: Option<u16>,

    #[arg(long, value_parser=parse_address)]
    pub address: Option<(String, u8)>,

    #[arg(long)]
    pub endpoint_address: Option<u8>,

    #[arg(long)]
    pub interface_number: Option<u8>,
}

impl Default for DevelOptions {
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

pub fn hex_or_decimal(s: &str) -> Result<u16, ParseIntError> {
    if s.to_ascii_lowercase().starts_with("0x") {
        u16::from_str_radix(&s[2..], 16)
    } else {
        #[allow(clippy::from_str_radix_10)] // For consistency with code above
        u16::from_str_radix(s, 10)
    }
}

fn parse_address(s: &str) -> Result<(String, u8), String> {
    let (bus, addr) = s
        .split_once(':')
        .ok_or_else(|| "invalid address format: expected bus:address".to_string())?;
    let addr = addr.parse().map_err(|e: ParseIntError| e.to_string())?;
    Ok((bus.to_string(), addr))
}

#[derive(Subcommand)]
pub enum Command {
    /// Show supported keys and modifiers
    ShowKeys,

    /// Validate key mappings config on stdin
    Validate(ConfigParams),

    /// Upload key mappings from stdin to device
    Upload(ConfigParams),

    /// Select LED backlight mode
    Led(LedCommand),
}

#[derive(Parser)]
pub struct ConfigParams {
    /// Path to config file to upload.
    /// If not given, read from stdin.
    pub config_path: Option<OsString>,
}

#[derive(Parser)]
pub struct LedCommand {
    #[arg(num_args=0.., allow_hyphen_values=true)]
    pub args: Vec<String>,
}
