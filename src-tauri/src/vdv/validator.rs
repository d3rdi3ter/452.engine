// vdv/validator.rs – VDV452 dataset validator (Phase 1 skeleton)

use serde::{Deserialize, Serialize};
use crate::EngineResult;
use super::parser::ParsedDataset;

#[derive(Debug, Serialize, Deserialize)]
pub struct ValidationReport {
    pub valid: bool,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
}

/// Validates a pre-parsed dataset (given as JSON string from parser::parse)
pub fn validate_json(json: &str) -> EngineResult<ValidationReport> {
    let dataset: ParsedDataset = match serde_json::from_str(json) {
        Ok(d) => d,
        Err(e) => return EngineResult::err(format!("Failed to deserialise dataset: {e}")),
    };
    validate(&dataset)
}

pub fn validate(dataset: &ParsedDataset) -> EngineResult<ValidationReport> {
    let mut warnings = Vec::new();
    let errors: Vec<String> = Vec::new();

    if dataset.language == "unknown" {
        warnings.push("Could not detect dataset language (de/en). Please specify manually.".into());
    }

    // Minimal ITCS required tables per VDV452 spec (§9 "Mindestumfang-ITCS")
    let required = ["REC_ORT", "REC_LID", "LID_VERLAUF", "REC_FRT", "FIRMENKALENDER",
                    "MENGE_TAGESART", "BASIS_VER_GUELTIGKEIT"];

    for req in &required {
        if !dataset.tables_found.iter().any(|t| t == req) {
            warnings.push(format!("ITCS minimum table missing: {req}"));
        }
    }

    EngineResult::ok(ValidationReport {
        valid: errors.is_empty(),
        warnings,
        errors,
    })
}
