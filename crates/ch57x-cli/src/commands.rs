use std::io::{self, BufReader, Read, Write as _};

use anyhow::{anyhow, Context as _, Result};
use itertools::Itertools as _;
use strum::EnumMessage as _;
use strum::IntoEnumIterator as _;

use ch57x_lib::config::Config;
use ch57x_lib::device::{self, DeviceFilter};
use ch57x_lib::keyboard::{
    find_keyboard_definition, Key, KnobAction, MediaCode, Modifier, WellKnownCode,
};

use crate::macro_lang::parse_dsl;
use crate::options::{BindArgs, Command, ConfigParams, LedCommand, Options};

// ── Entry point ───────────────────────────────────────────────────────────────

pub async fn run(options: Options) -> Result<()> {
    let filter: DeviceFilter = options.devel.into();
    match options.command {
        Command::ShowKeys => show_keys(),
        Command::Validate(params) => validate(params),
        Command::Upload(params) => upload(params, &filter).await,
        Command::Led(cmd) => set_led(cmd, &filter).await,
        Command::Bind(args) => bind(args, &filter).await,
    }
}

// ── show-keys ─────────────────────────────────────────────────────────────────

pub fn show_keys() -> Result<()> {
    println!("Modifiers:");
    for m in Modifier::iter() {
        println!("  - {}", m.get_serializations().iter().join(" / "));
    }

    println!();
    println!("Keys:");
    for c in WellKnownCode::iter() {
        println!("  - {c}");
    }

    println!();
    println!("Custom key (decimal code): <110>");

    println!();
    println!("Media keys:");
    for c in MediaCode::iter() {
        println!("  - {}", c.get_serializations().iter().join(" / "));
    }

    println!();
    println!("Mouse actions:");
    println!("  - click / rclick / mclick");
    println!("  - click(left+right)          multi-button click");
    println!("  - wheel(-3) / wheelup / wheeldown");
    println!("  - move(5,0)                  relative mouse move");
    println!("  - drag(left,0,5)             drag with buttons held");
    println!("  - ctrl-click / shift-wheelup modifier + mouse");

    println!();
    println!("DSL shortcuts (macro-lang):");
    println!("  - copy / paste / cut / undo / redo / save / select-all");
    println!("  - vol+ / vol-  (volume up/down)");
    println!("  - ctrl+c  (+ is alias for -)");
    println!("  - ^c / !f4 / #d  (AHK-style: ^=ctrl, !=alt, #=win)");
    println!("  - sequences: ctrl+c, ctrl+v  (comma separated)");
    Ok(())
}

// ── validate ──────────────────────────────────────────────────────────────────

pub fn validate(params: ConfigParams) -> Result<()> {
    let config = load_config(&params).context("load mapping config")?;
    config.render().context("render mappings config")?;
    println!("config is valid 👌");
    Ok(())
}

// ── upload ────────────────────────────────────────────────────────────────────

pub async fn upload(params: ConfigParams, filter: &DeviceFilter) -> Result<()> {
    let config = load_config(&params).context("load mapping config")?;
    device::upload_config(config, filter).await
}

// ── led ───────────────────────────────────────────────────────────────────────

pub async fn set_led(cmd: LedCommand, filter: &DeviceFilter) -> Result<()> {
    device::set_led(&mut cmd.args.clone(), filter).await
}

// ── bind (interactive) ────────────────────────────────────────────────────────

pub async fn bind(args: BindArgs, filter: &DeviceFilter) -> Result<()> {
    // 1. Discover the device to learn its layout.
    let device_info = device::find_device(filter)
        .await
        .context("finding CH57x keyboard")?;
    let product_id = device_info.product_id();
    let def = find_keyboard_definition(product_id)
        .ok_or_else(|| anyhow!("unsupported device (product_id=0x{product_id:04x})"))?;

    let rows = def.default_rows;
    let cols = def.default_columns;
    let knobs = def.default_knobs;

    // 2. Build a numbered list of bindable positions.
    #[derive(Debug)]
    enum Position {
        Button { row: u8, col: u8 },
        Knob { idx: u8, action: KnobAction },
    }

    let mut positions: Vec<(String, Position)> = Vec::new();

    for r in 0..rows {
        for c in 0..cols {
            positions.push((
                format!("Button [{r},{c}]"),
                Position::Button { row: r, col: c },
            ));
        }
    }
    for k in 0..knobs {
        positions.push((
            format!("Knob {} — CCW (counter-clockwise)", k + 1),
            Position::Knob {
                idx: k,
                action: KnobAction::RotateCCW,
            },
        ));
        positions.push((
            format!("Knob {} — Press", k + 1),
            Position::Knob {
                idx: k,
                action: KnobAction::Press,
            },
        ));
        positions.push((
            format!("Knob {} — CW (clockwise)", k + 1),
            Position::Knob {
                idx: k,
                action: KnobAction::RotateCW,
            },
        ));
    }

    // 3. Show the menu.
    println!(
        "Layer {} — detected {}×{} keyboard with {} knob(s).\n",
        args.layer, rows, cols, knobs
    );
    println!("Select a key/knob to bind:");
    for (i, (label, _)) in positions.iter().enumerate() {
        println!("  {:2}. {label}", i + 1);
    }

    // 4. Read selection.
    let choice = prompt_usize("\nEnter number: ", 1, positions.len())?;
    let (_, position) = positions.remove(choice - 1);

    // 5. Read macro DSL.
    println!();
    println!("Macro DSL — examples: ctrl+c  copy  vol+  ^z  wheelup  ctrl-click");
    let macro_str = prompt_line("Enter macro: ")?;
    let macro_ = parse_dsl(macro_str.trim())?;

    let key = match position {
        Position::Button { row, col } => Key::Button(row * cols + col),
        Position::Knob { idx, action } => Key::Knob(idx, action),
    };

    // 6. Open device and send the single binding.
    println!("\nConnecting to device…");
    let (interface, endpoint, pid) = device::open_device(filter).await?;
    let keyboard = device::create_driver(pid, rows * cols, knobs)?;
    let mut output = Vec::new();
    keyboard
        .bind_key(args.layer, key, &macro_, &mut output)
        .context("encoding key binding")?;
    device::send_to_device(&interface, endpoint, &output).await?;

    println!("✓ Binding uploaded.");
    Ok(())
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn load_config(params: &ConfigParams) -> Result<Config> {
    let mut stdin_reader: BufReader<io::StdinLock<'static>>;
    let mut file_reader: BufReader<std::fs::File>;

    let reader: &mut dyn Read = match &params.config_path {
        Some(path) => {
            let file = std::fs::File::open(path).context("open config file")?;
            file_reader = BufReader::new(file);
            &mut file_reader
        }
        None => {
            stdin_reader = BufReader::new(io::stdin().lock());
            &mut stdin_reader
        }
    };

    let mut content = String::new();
    reader.read_to_string(&mut content)?;
    toml::from_str(&content).context("parse config")
}

fn prompt_line(msg: &str) -> Result<String> {
    print!("{msg}");
    io::stdout().flush()?;
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    Ok(line
        .trim_end_matches('\n')
        .trim_end_matches('\r')
        .to_string())
}

fn prompt_usize(msg: &str, min: usize, max: usize) -> Result<usize> {
    loop {
        let s = prompt_line(msg)?;
        match s.trim().parse::<usize>() {
            Ok(n) if n >= min && n <= max => return Ok(n),
            _ => println!("Please enter a number between {min} and {max}."),
        }
    }
}
