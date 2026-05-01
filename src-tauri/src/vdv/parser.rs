// vdv/parser.rs – VDV452 dataset parser (Phase 1 skeleton)
//
// In Phase 2 this will grow into a full parser respecting the column specs from the spec.
// For Phase 1 it provides the interface and basic structure detection.

use serde::{Deserialize, Serialize};
use crate::EngineResult;
use super::lang::{detect_language, DatasetLanguage};

#[derive(Debug, Deserialize, Serialize)]
pub struct ParseArgs {
    pub data: String,
    pub language: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ParsedDataset {
    pub language: String,
    pub tables_found: Vec<String>,
    pub row_count: usize,
}

/// Entry point for parsing a raw VDV452 text dataset
pub fn parse(args: ParseArgs) -> EngineResult<ParsedDataset> {
    // Detect tables by scanning for lines starting with "tbl;"
    let table_names: Vec<String> = args
        .data
        .lines()
        .filter(|l| l.starts_with("tbl;"))
        .map(|l| {
            l.trim_start_matches("tbl;")
                .split(';')
                .next()
                .unwrap_or("")
                .trim()
                .to_uppercase()
        })
        .collect();

    let table_refs: Vec<&str> = table_names.iter().map(|s| s.as_str()).collect();

    let detected = if args.language == "de" {
        DatasetLanguage::German
    } else if args.language == "en" {
        DatasetLanguage::English
    } else {
        detect_language(&table_refs)
    };

    let language_str = match detected {
        DatasetLanguage::German  => "de",
        DatasetLanguage::English => "en",
        DatasetLanguage::Unknown => "unknown",
    };

    let row_count = args.data.lines().count();

    EngineResult::ok(ParsedDataset {
        language: language_str.to_string(),
        tables_found: table_names,
        row_count,
    })
}
