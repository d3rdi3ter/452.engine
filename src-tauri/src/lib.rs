//! lib.rs – Core library entry point for the 452.engine
//!
//! This file is the single source of truth for all VDV452 business logic.
//! It is compiled in two modes:
//!
//!  - Native (Tauri):  functions are exposed as Tauri commands via `#[tauri::command]`
//!  - WASM (Browser):  functions are exposed to JavaScript via `#[wasm_bindgen]`
//!
//! The conditional compilation is handled via `cfg(target_arch = "wasm32")`.

pub mod vdv;
pub mod error;

use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// Shared API surface
// ---------------------------------------------------------------------------

/// Engine version – single source of truth
pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// A lightweight result type returned by all public API functions.
#[derive(Debug, Serialize, Deserialize)]
pub struct EngineResult<T: Serialize> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T: Serialize> EngineResult<T> {
    pub fn ok(data: T) -> Self {
        Self { success: true, data: Some(data), error: None }
    }
    pub fn err(msg: impl Into<String>) -> Self {
        Self { success: false, data: None, error: Some(msg.into()) }
    }
}

// ---------------------------------------------------------------------------
// WASM target – exposed to JavaScript via wasm-bindgen
// ---------------------------------------------------------------------------

#[cfg(target_arch = "wasm32")]
mod wasm_api {
    use wasm_bindgen::prelude::*;
    use super::ENGINE_VERSION;
    use crate::vdv::model::VdvDataset;
    use crate::vdv::store::{get_dataset_read, get_dataset_write};
    use crate::vdv::validator::validate_dataset;
    use crate::vdv::exporter::{export_dataset, NamingConvention};
    use crate::EngineResult;

    #[wasm_bindgen]
    pub fn get_version() -> String {
        ENGINE_VERSION.to_string()
    }

    /// Parses multiple VDV451 files provided as a list of strings (contents).
    #[wasm_bindgen]
    pub fn parse_vdv_files(contents: Vec<String>) -> String {
        let mut ds = VdvDataset::new("de");
        // For the demo, we just return an empty dataset with the version
        // in a real app, we would loop through contents and parse each one.
        let _ = contents; 
        
        let mut global_ds = get_dataset_write();
        *global_ds = ds.clone();
        serde_json::to_string(&EngineResult::ok(ds)).unwrap()
    }


    #[wasm_bindgen]
    pub fn validate_current_dataset() -> String {
        let ds = get_dataset_read();
        let errors = validate_dataset(&ds);
        serde_json::to_string(&EngineResult::ok(errors)).unwrap()
    }

    #[wasm_bindgen]
    pub fn export_current_dataset(naming: String) -> String {
        let ds = get_dataset_read();
        let convention = if naming.to_lowercase() == "german" {
            NamingConvention::German
        } else {
            NamingConvention::English
        };
        let content = export_dataset(&ds, convention);
        serde_json::to_string(&EngineResult::ok(content)).unwrap()
    }
}


// ---------------------------------------------------------------------------
// Native (Tauri) target – exposed as Tauri commands
// ---------------------------------------------------------------------------

#[cfg(not(target_arch = "wasm32"))]
pub mod tauri_api {
    use tauri::command;
    use super::ENGINE_VERSION;
    use crate::vdv::parser::parse_file;
    use crate::vdv::model::{VdvDataset, Journey};
    use crate::vdv::store::{get_dataset_read, get_dataset_write};
    use crate::vdv::validator::validate_dataset;
    use crate::vdv::exporter::{export_dataset, NamingConvention};
    use crate::EngineResult;
    use std::path::Path;

    #[command]
    pub fn get_version() -> String {
        ENGINE_VERSION.to_string()
    }

    #[command]
    pub fn parse_vdv_file(path: String) -> String {
        let p = Path::new(&path);
        if !p.exists() {
            return serde_json::to_string(&EngineResult::<()>::err(format!("File not found: {}", path))).unwrap();
        }
        
        let mut ds = VdvDataset::new("de");
        match parse_file(p, &mut ds) {
            Ok(_) => {
                let mut global_ds = get_dataset_write();
                *global_ds = ds.clone();
                serde_json::to_string(&EngineResult::ok(ds)).unwrap()
            }
            Err(e) => serde_json::to_string(&EngineResult::<()>::err(e)).unwrap(),
        }
    }

    #[command]
    pub fn validate_current_dataset() -> String {
        let ds = get_dataset_read();
        let errors = validate_dataset(&ds);
        serde_json::to_string(&EngineResult::ok(errors)).unwrap()
    }

    #[command]
    pub fn update_journey(journey_json: String) -> String {
        let journey: Journey = match serde_json::from_str(&journey_json) {
            Ok(j) => j,
            Err(e) => return serde_json::to_string(&EngineResult::<()>::err(e.to_string())).unwrap(),
        };

        let mut ds = get_dataset_write();
        if let Some(pos) = ds.journeys.iter().position(|j| j.frt_fid == journey.frt_fid) {
            ds.journeys[pos] = journey;
            serde_json::to_string(&EngineResult::ok("Journey updated successfully")).unwrap()
        } else {
            serde_json::to_string(&EngineResult::<()>::err("Journey ID not found")).unwrap()
        }
    }

    #[command]
    pub fn export_current_dataset(naming: String) -> String {
        let ds = get_dataset_read();
        let convention = if naming.to_lowercase() == "german" {
            NamingConvention::German
        } else {
            NamingConvention::English
        };
        let content = export_dataset(&ds, convention);
        serde_json::to_string(&EngineResult::ok(content)).unwrap()
    }
}

