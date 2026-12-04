use ch57x_lib::api_types::{ConfigData, ValidationSummary};
use ch57x_lib::bridge::{
    available_keys, detect_devices, example_config, listen_for_devices, supported_layouts,
    upload_config, validate_config, AvailableKeys, DetectedDevice, KeyboardLayoutInfo,
};
use tauri::Emitter;
use tauri_specta::{collect_commands, Builder};
use tokio_stream::StreamExt;

fn make_specta_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new().commands(collect_commands![
        cmd_supported_layouts,
        cmd_example_config,
        cmd_validate_config,
        cmd_available_keys,
        cmd_upload_config,
        cmd_detect_devices,
    ])
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = make_specta_builder();

    #[cfg(debug_assertions)]
    builder
        .export(
            specta_typescript::Typescript::default(),
            "../src/bindings.ts",
        )
        .expect("Failed to export typescript bindings");

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| {
            builder.mount_events(app);
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                if let Ok(mut stream) = listen_for_devices() {
                    while let Some(device) = stream.next().await {
                        let _ = handle.emit("device-connected", device);
                    }
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[tauri::command]
#[specta::specta]
fn cmd_supported_layouts() -> Vec<KeyboardLayoutInfo> {
    supported_layouts()
}

#[tauri::command]
#[specta::specta]
fn cmd_example_config() -> String {
    example_config()
}

#[tauri::command]
#[specta::specta]
fn cmd_validate_config(config: ConfigData) -> Result<ValidationSummary, String> {
    validate_config(config).map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
fn cmd_available_keys() -> AvailableKeys {
    available_keys()
}

#[tauri::command]
#[specta::specta]
async fn cmd_upload_config(config: ConfigData) -> Result<(), String> {
    upload_config(config, None).await.map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
async fn cmd_detect_devices() -> Vec<DetectedDevice> {
    detect_devices().await
}
