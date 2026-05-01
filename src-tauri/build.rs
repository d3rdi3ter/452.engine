// build.rs – Required by tauri-build for native builds only
fn main() {
    let target = std::env::var("TARGET").unwrap_or_default();
    if target.contains("wasm32") {
        return;
    }
    tauri_build::build();
}

