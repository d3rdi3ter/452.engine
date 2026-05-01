// build.rs – Required by tauri-build for native builds only
fn main() {
    // Only run tauri-build for native targets (not WASM)
    #[cfg(not(target_arch = "wasm32"))]
    tauri_build::build()
}
