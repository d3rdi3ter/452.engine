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
    use crate::vdv::parser::ParseArgs;

    /// Returns the engine version string.
    #[wasm_bindgen]
    pub fn get_version() -> String {
        ENGINE_VERSION.to_string()
    }

    /// Parses a raw VDV452 dataset (CSV-like text content).
    /// `language` must be `"de"` (German filenames) or `"en"` (English filenames).
    #[wasm_bindgen]
    pub fn parse_vdv_dataset(data: &str, language: &str) -> String {
        let args = ParseArgs {
            data: data.to_string(),
            language: language.to_string(),
        };
        let result = crate::vdv::parser::parse(args);
        serde_json::to_string(&result).unwrap_or_else(|e| {
            format!(r#"{{"success":false,"error":"{}"}}"#, e)
        })
    }

    /// Validates an already-parsed dataset (expects JSON string from parse_vdv_dataset).
    #[wasm_bindgen]
    pub fn validate_vdv_dataset(json: &str) -> String {
        let result = crate::vdv::validator::validate_json(json);
        serde_json::to_string(&result).unwrap_or_else(|e| {
            format!(r#"{{"success":false,"error":"{}"}}"#, e)
        })
    }
}

// ---------------------------------------------------------------------------
// Native (Tauri) target – exposed as Tauri commands
// ---------------------------------------------------------------------------

#[cfg(not(target_arch = "wasm32"))]
pub mod tauri_api {
    use tauri::command;
    use super::ENGINE_VERSION;
    use crate::vdv::parser::ParseArgs;

    /// Returns the engine version string.
    #[command]
    pub fn get_version() -> String {
        ENGINE_VERSION.to_string()
    }

    /// Parses a raw VDV452 dataset on the native side.
    #[command]
    pub fn parse_vdv_dataset(data: String, language: String) -> String {
        let args = ParseArgs { data, language };
        let result = crate::vdv::parser::parse(args);
        serde_json::to_string(&result).unwrap_or_else(|e| {
            format!(r#"{{"success":false,"error":"{}"}}"#, e)
        })
    }

    /// Validates an already-parsed dataset.
    #[command]
    pub fn validate_vdv_dataset(json: String) -> String {
        let result = crate::vdv::validator::validate_json(&json);
        serde_json::to_string(&result).unwrap_or_else(|e| {
            format!(r#"{{"success":false,"error":"{}"}}"#, e)
        })
    }
}
