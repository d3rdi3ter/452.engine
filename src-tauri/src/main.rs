#![cfg(not(target_arch = "wasm32"))]
// main.rs – Tauri application entry point (native desktop only)
// This file is NOT compiled for WASM targets.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            engine_core::tauri_api::get_version,
            engine_core::tauri_api::parse_vdv_file,
            engine_core::tauri_api::validate_current_dataset,
            engine_core::tauri_api::update_journey,
            engine_core::tauri_api::export_current_dataset,
        ])
        .run(tauri::generate_context!())
        .expect("error while running 452.engine");
}
