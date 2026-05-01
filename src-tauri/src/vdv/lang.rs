// vdv/lang.rs – German ↔ English table name mapping
//
// This is the canonical mapping derived from the two VDV452 specifications:
//   - German:  452v1_6__sds.rtf  (v1.6.1)
//   - English: 452v1-6-2-ses.rtf (v1.6.2)
//
// The numeric file-code (e.g. 993) is used by both language versions.

use std::collections::HashMap;

/// Detected language of an incoming VDV452 dataset
#[derive(Debug, Clone, PartialEq)]
pub enum DatasetLanguage {
    German,
    English,
    Unknown,
}

/// A single table entry: German name, English name, numeric file code
#[derive(Debug, Clone)]
pub struct TableEntry {
    pub german: &'static str,
    pub english: &'static str,
    pub code: u16,
    /// Category for grouping in the UI
    pub category: &'static str,
}

/// Full mapping of all VDV452 tables (source of truth from the RTF specs)
pub fn table_registry() -> Vec<TableEntry> {
    vec![
        // ── Kalenderdaten / Calendar data ────────────────────────────────────
        TableEntry { german: "BASIS_VER_GUELTIGKEIT", english: "BASE_VERSION_VALID", code: 993, category: "calendar" },
        TableEntry { german: "MENGE_BASIS_VERSIONEN",  english: "BASE_VERSION",        code: 485, category: "calendar" },
        TableEntry { german: "FIRMENKALENDER",         english: "PERIOD",              code: 348, category: "calendar" },
        TableEntry { german: "MENGE_TAGESART",         english: "DAY_TYPE",            code: 290, category: "calendar" },

        // ── Ortsdaten / Location data ─────────────────────────────────────────
        TableEntry { german: "MENGE_ONR_TYP",  english: "POINT_TYPE",       code: 998, category: "location" },
        TableEntry { german: "MENGE_ORT_TYP",  english: "STOP_TYPE",        code: 997, category: "location" },
        TableEntry { german: "REC_OM",         english: "ACTIVATION_POINT", code: 295, category: "location" },
        TableEntry { german: "REC_HP",         english: "STOP_POINT",       code: 229, category: "location" },
        TableEntry { german: "REC_ORT",        english: "STOP",             code: 253, category: "location" },

        // ── Betriebsdaten / Operating data ───────────────────────────────────
        TableEntry { german: "FAHRZEUG",              english: "VEHICLE",              code: 443, category: "operating" },
        TableEntry { german: "ZUL_VERKEHRSBETRIEB",   english: "TRANSPORT_COMPANY",    code: 992, category: "operating" },
        TableEntry { german: "MENGE_BEREICH",         english: "OPERATING_DEPARTMENT", code: 333, category: "operating" },
        TableEntry { german: "MENGE_FZG_TYP",         english: "VEHICLE_TYPE",         code: 293, category: "operating" },
        TableEntry { german: "REC_ANR",               english: "ANNOUNCEMENT",         code: 996, category: "operating" },
        TableEntry { german: "REC_ZNR",               english: "DESTINATION",          code: 994, category: "operating" },

        // ── Netzdaten / Network data ──────────────────────────────────────────
        TableEntry { german: "REC_SEL",              english: "LINK",                        code: 299, category: "network" },
        TableEntry { german: "REC_SEL_ZP",           english: "POINT_ON_LINK",               code: 995, category: "network" },
        TableEntry { german: "MENGE_FGR",            english: "TIMING_GROUP",                code: 222, category: "network" },
        TableEntry { german: "ORT_HZTF",             english: "WAIT_TIME",                   code: 999, category: "network" },
        TableEntry { german: "SEL_FZT_FELD",         english: "TRAVEL_TIME",                 code: 282, category: "network" },
        TableEntry { german: "REC_UEB",              english: "DEAD_RUN",                    code: 225, category: "network" },
        TableEntry { german: "UEB_FZT",             english: "DEAD_RUN_TIME",               code: 247, category: "network" },
        TableEntry { german: "MENGE_FAHRTART",       english: "JOURNEY_TYPE",                code: 332, category: "network" },
        TableEntry { german: "FLAECHEN_ZONE",        english: "ZONE",                        code: 571, category: "network" },
        TableEntry { german: "FL_ZONE_ORT",          english: "ZONE_POINT",                  code: 539, category: "network" },
        TableEntry { german: "MENGE_FLAECHEN_ZONE_TYP", english: "ZONE_TYPE",               code: 572, category: "network" },
        TableEntry { german: "SEL_FZT_FELD_ZP",     english: "POINT_ON_LINK_TRAVEL_TIME",   code: 540, category: "network" },

        // ── Liniendaten / Line data ───────────────────────────────────────────
        TableEntry { german: "LID_VERLAUF", english: "ROUTE_SEQUENCE", code: 246, category: "line" },
        TableEntry { german: "REC_LID",     english: "LINE",           code: 226, category: "line" },

        // ── Fahrplandaten / Timetable data ────────────────────────────────────
        TableEntry { german: "REC_FRT",     english: "JOURNEY",            code: 715, category: "timetable" },
        TableEntry { german: "REC_FRT_HZT", english: "JOURNEY_WAIT_TIME",  code: 308, category: "timetable" },
        TableEntry { german: "REC_UMLAUF",  english: "BLOCK",              code: 310, category: "timetable" },

        // ── Anschlussdaten / Transfer data ────────────────────────────────────
        TableEntry { german: "EINZELANSCHLUSS", english: "JOURNEY_CONNECTION", code: 432, category: "transfer" },
        TableEntry { german: "REC_UMS",         english: "INTERCHANGE",        code: 232, category: "transfer" },

        // ── Elektromobilität / Electromobility ────────────────────────────────
        TableEntry { german: "MENGE_BATTERIE_TYP",    english: "BATTERY_TYPE",                     code: 601, category: "electro" },
        TableEntry { german: "LADESTATION",           english: "CHARGING_STATION",                 code: 602, category: "electro" },
        TableEntry { german: "LADEPUNKT",             english: "CHARGING_POINT",                   code: 603, category: "electro" },
        TableEntry { german: "LADEPUNKT_ORT",         english: "CHARGING_POINT_STOP",              code: 604, category: "electro" },
        TableEntry { german: "LADEPROFIL",            english: "CHARGING_PROFILE",                 code: 605, category: "electro" },
        TableEntry { german: "LADEPUNKT_LADEPROFIL",  english: "CHARGING_POINT_CHARGING_PROFILE",  code: 606, category: "electro" },
        TableEntry { german: "FZG_TYP_LADEPROFIL",   english: "VEHICLE_TYPE_CHARGING_PROFILE",    code: 608, category: "electro" },
        TableEntry { german: "LADE_VORGANG",          english: "CHARGING_PROCESS",                 code: 607, category: "electro" },
    ]
}

/// Build a fast lookup: German table name → TableEntry
pub fn german_index() -> HashMap<&'static str, &'static TableEntry> {
    // SAFETY: table_registry() returns 'static refs
    Box::leak(Box::new(table_registry()))
        .iter()
        .map(|e| (e.german, e))
        .collect()
}

/// Build a fast lookup: English table name → TableEntry
pub fn english_index() -> HashMap<&'static str, &'static TableEntry> {
    Box::leak(Box::new(table_registry()))
        .iter()
        .map(|e| (e.english, e))
        .collect()
}

/// Detect dataset language from a list of table names found in the dataset.
/// Returns German if any well-known German name is present, English otherwise.
pub fn detect_language(table_names: &[&str]) -> DatasetLanguage {
    let german_markers = ["REC_ORT", "REC_FRT", "REC_LID", "LID_VERLAUF",
                          "FIRMENKALENDER", "REC_HP", "FAHRZEUG"];
    let english_markers = ["STOP", "JOURNEY", "LINE", "ROUTE_SEQUENCE",
                           "PERIOD", "STOP_POINT", "VEHICLE"];

    let german_hits: usize = table_names.iter()
        .filter(|n| german_markers.contains(n))
        .count();
    let english_hits: usize = table_names.iter()
        .filter(|n| english_markers.contains(n))
        .count();

    match (german_hits, english_hits) {
        (g, _) if g > 0 => DatasetLanguage::German,
        (_, e) if e > 0 => DatasetLanguage::English,
        _ => DatasetLanguage::Unknown,
    }
}

/// Helper: Get English name from German name
pub fn to_english(german: &str) -> Option<String> {
    table_registry().into_iter()
        .find(|e| e.german == german)
        .map(|e| e.english.to_string())
}

/// Helper: Get German name from English name
pub fn to_german(english: &str) -> Option<String> {
    table_registry().into_iter()
        .find(|e| e.english == english)
        .map(|e| e.german.to_string())
}

