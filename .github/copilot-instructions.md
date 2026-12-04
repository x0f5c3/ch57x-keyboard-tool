# ch57x-keyboard-tool — Copilot Instructions

## Build & Test

```bash
# Build CLI
cargo build --package ch57x-keyboard-tool-cli

# Run all tests
cargo test

# Run a single test by name
cargo test test_reorient_grid

# Build the Tauri GUI (from tauri-gui/)
cd tauri-gui && npm run tauri dev        # development
cd tauri-gui && npm run tauri build      # production
```

## Architecture

This is a Rust workspace with three crates and a Tauri frontend:

```
crates/ch57x-lib/     — Core library (shared by CLI and GUI)
crates/ch57x-cli/     — CLI commands, interactive binding, and macro DSL
tauri-gui/src-tauri/  — Tauri backend (wraps ch57x-lib via #[tauri::command])
tauri-gui/src/        — React + TypeScript frontend (Tailwind + shadcn/ui)
```

### ch57x-lib internals

- **`config.rs`** — Deserializes TOML config into `Config` → `Layer` → `Macro`. `Config::render()` validates and flattens the grid (applying orientation transforms) into `FlatLayer`.
- **`keyboard/mod.rs`** — Defines the `Keyboard` trait (`bind_key`, `set_led`), all key/modifier enums, and the `Macro` type. Also holds `KEYBOARDS: &[KeyboardDefinition]` — the registry used to dispatch to the right driver by product ID.
- **`keyboard/k884x.rs`** and **`keyboard/k8890.rs`** — Concrete USB protocol implementations for the two keyboard families (0x8840/0x8842 and 0x8890).
- **`device.rs`** — Shared USB discovery, filtering, driver creation, and upload logic; flushes buffered messages via `nusb` interrupt transfers.
- **`bridge.rs`** — GUI DTO conversion and device/layout APIs called by Tauri commands. Also implements connection notifications (`listen_for_devices`) using `nusb::watch_devices`.
- **`api_types.rs`** — Structured GUI configuration and macro DTOs, converted to domain types.
- **`app.rs`** and **`options.rs`** — Legacy, unexported CLI implementations; the active CLI lives in `crates/ch57x-cli/src/`.

### Tauri GUI type bindings

TypeScript bindings in `tauri-gui/src/bindings.ts` are **auto-generated** by `tauri-specta` when the debug GUI starts. Do not edit that file manually. To regenerate, run the Tauri dev app.

Rust types exposed to the frontend must derive both `#[derive(serde::Serialize)]` and `#[derive(specta::Type)]`.

## Key Conventions

### Adding a new keyboard model
1. Implement `Keyboard` trait in a new file under `crates/ch57x-lib/src/keyboard/`.
2. Add a `KeyboardDefinition` entry to the `KEYBOARDS` slice in `keyboard/mod.rs`.
3. Add the product ID to `PRODUCT_IDS` in `consts.rs`.

### USB protocol
All communication is 64-byte interrupt transfers. Driver implementations call `send_message(output, &msg)` (from `keyboard/mod.rs`) to append a padded 64-byte frame to the output buffer. The buffer is flushed by `device::send_to_device` after all keys are encoded.

### Config format
The config file is **TOML** (despite some references to `.yaml` in older docs). Key macros are parsed as comma-separated `Accord` strings, e.g. `"ctrl-alt-del,a"`. An `Accord` is `modifier-...-keycode` with case-insensitive names via `strum`.

### Orientation
`Config::render()` applies an orientation transform (`Normal`, `UpsideDown`, `Clockwise`, `CounterClockwise`) to reorder the flat button list before encoding. The physical-to-virtual mapping lives in `reorient_grid`.

### Error handling
Use `anyhow` throughout. Prefer `.context("…")` for wrapping errors with call-site context.
