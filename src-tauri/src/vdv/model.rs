// vdv/model.rs – In-Memory Datenmodell für VDV452
//
// Alle Entitäten sind nach dem englischen Standard aus der VDV452 v1.6.2 (ses) benannt.
// Felder folgen exakt den Attributen der Spezifikation (Typen, Wertebereiche).
// Option<T> = nullable/optionale Felder laut Spec.

use serde::{Deserialize, Serialize};

// ────────────────────────────────────────────────────────────────────────────
// Metadaten einer geparsten Datei
// ────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileHeader {
    pub table_name: String,
    pub table_name_de: String,
    pub table_code: Option<u16>,
    pub charset: String,
    pub source: Option<String>,
    pub version: Option<String>,
    pub columns: Vec<String>,
    pub row_count: usize,
}

// ────────────────────────────────────────────────────────────────────────────
// Kalenderdaten  /  Calendar data
// ────────────────────────────────────────────────────────────────────────────

/// BASIS_VER_GUELTIGKEIT (993) – Gültigkeitszeitraum der Basisversionen
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BaseVersionValid {
    pub ver_gueltigkeit: i64,  // decimal(8) – Datum YYYYMMDD
    pub basis_version: i64,    // decimal(9)
}

/// MENGE_BASIS_VERSIONEN (485) – Versionshaltung
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BaseVersion {
    pub basis_version: i64,         // decimal(9) P
    pub basis_version_text: String, // char(40) ISO 8859-1
}

/// FIRMENKALENDER (348) – Betriebskalender
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Period {
    pub basis_version: i64,            // decimal(9) P1
    pub betriebstag: i64,              // decimal(8) P2 – YYYYMMDD
    pub betriebstag_text: Option<String>, // char(40) ISO 8859-1
    pub tagesart_nr: u16,              // decimal(3)
}

/// MENGE_TAGESART (290) – Tagesarten
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DayType {
    pub basis_version: i64,    // decimal(9) P1
    pub tagesart_nr: u16,      // decimal(3) P2
    pub tagesart_text: String, // char(40) ISO 8859-1
}

// ────────────────────────────────────────────────────────────────────────────
// Ortsdaten  /  Location data
// ────────────────────────────────────────────────────────────────────────────

/// MENGE_ONR_TYP (998) – Funktionale Ortstypen
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PointType {
    pub basis_version: i64,   // decimal(9) P1
    pub onr_typ_nr: u8,       // decimal(2) P2: 1=HP,2=BHOF,3=OM,4=LSA,5=RZP,6=BP,7=GP
    pub str_onr_typ: String,  // char(6) ISO 8859-1
    pub onr_typ_text: String, // char(40) ISO 8859-1
}

/// MENGE_ORT_TYP (997) – Gruppierungsmerkmale für Orte
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StopType {
    pub basis_version: i64,  // decimal(9) P1
    pub ort_typ_nr: u8,      // decimal(2) P2: 1=Haltestelle, 2=Betriebshof
    pub ort_typ_text: String, // char(40)
}

/// REC_HP (229) – Netzpunkte / StopPoints
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StopPoint {
    pub basis_version: i64,     // decimal(9) P1
    pub onr_typ_nr: u8,         // decimal(2) P2
    pub ort_nr: i64,            // decimal(6) P3
    pub haltepunkt_nr: u8,      // decimal(2) 0..99
    pub zusatz_info: Option<String>, // char(40) ISO 8859-1
    // v1.6.2 additions
    pub hst_nr_international: Option<String>, // char(30)
    pub einfangbereich: Option<u32>,          // decimal(3)
}

/// REC_OM (295) – Ortsmarken / Activation Points
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ActivationPoint {
    pub basis_version: i64,     // decimal(9) P1
    pub onr_typ_nr: u8,         // decimal(2) P2: 3..4
    pub ort_nr: i64,            // decimal(6) P3
    pub orm_kuerzel: Option<String>, // char(6)
    pub ormacode: Option<u32>,       // decimal(5) 1..32765
    pub orm_text: Option<String>,    // char(40)
}

/// REC_ORT (253) – Haltestellen und Betriebshöfe / Stops
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Stop {
    pub basis_version: i64,             // decimal(9) P1
    pub onr_typ_nr: u8,                 // decimal(2) P2
    pub ort_nr: i64,                    // decimal(6) P3
    pub ort_name: String,               // char(40) ISO 8859-1
    pub ort_ref_ort: Option<i64>,       // decimal(6) – Referenzort
    pub ort_ref_ort_typ: Option<u8>,    // decimal(2) 1..2
    pub ort_ref_ort_langnr: Option<i64>,// decimal(7)
    pub ort_ref_ort_kuerzel: Option<String>, // char(8) ISO 8859-1
    pub ort_ref_ort_name: Option<String>,    // char(40) ISO 8859-1
    pub zone_wabe_nr: Option<u32>,      // decimal(5)
    pub ort_pos_laenge: Option<i64>,    // decimal(10) longitude * 1e6
    pub ort_pos_breite: Option<i64>,    // decimal(10) latitude * 1e6
    pub ort_pos_hoehe: Option<i64>,     // decimal(10)
    pub ort_richtung: Option<u16>,      // decimal(3) 0..359
    pub hast_nr_lokal: Option<i64>,     // decimal(9)
    pub hst_nr_national: Option<i64>,   // decimal(9)
    pub hst_nr_international: Option<String>, // char(30)
}

// ────────────────────────────────────────────────────────────────────────────
// Betriebsdaten  /  Operating data
// ────────────────────────────────────────────────────────────────────────────

/// FAHRZEUG (443) – Fahrzeuge / Vehicles
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Vehicle {
    pub basis_version: i64,    // decimal(9) P1
    pub fzg_nr: u32,           // decimal(4) P2
    pub fzg_typ_nr: Option<u16>, // decimal(3)
    pub polkenn: Option<String>, // char(20)
    pub unternehmen: Option<u16>, // decimal(3)
    pub fin: Option<String>,      // char(17) – Fahrgestellnummer
}

/// ZUL_VERKEHRSBETRIEB (992) – Verkehrsbetriebe / Transport Companies
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TransportCompany {
    pub basis_version: i64,         // decimal(9) P1
    pub unternehmen: u16,           // decimal(3) P2
    pub abk_unternehmen: Option<String>,    // char(6)
    pub betriebsgebiet_bez: Option<String>, // char(40)
}

/// MENGE_BEREICH (333) – Linienbereiche / Operating Departments
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OperatingDepartment {
    pub basis_version: i64,   // decimal(9) P1
    pub bereich_nr: u8,       // decimal(3) P2
    pub str_bereich: String,  // char(6)
    pub bereich_text: String, // char(40)
}

/// MENGE_FZG_TYP (293) – Fahrzeugtypen / Vehicle Types
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VehicleType {
    pub basis_version: i64,      // decimal(9) P1
    pub fzg_typ_nr: u16,         // decimal(3) P2
    pub fzg_laenge: Option<u8>,  // decimal(2) Meter
    pub fzg_typ_breite: Option<u16>, // decimal(3) cm
    pub fzg_typ_hoehe: Option<u16>,  // decimal(3) cm
    pub fzg_typ_gewicht: Option<u32>,// decimal(6) kg
    pub fzg_typ_sitz: Option<u16>,   // decimal(3)
    pub fzg_typ_steh: Option<u16>,   // decimal(3)
    pub fzg_typ_text: String,        // char(40)
    pub sonder_platz: Option<u16>,   // decimal(3)
    pub str_fzg_typ: Option<String>, // char(6)
    pub batterie_typ_nr: Option<u16>,// decimal(4)
    pub verbrauch_distanz: Option<u32>, // decimal(5) Wh/km
    pub verbrauch_zeit: Option<u32>,    // decimal(5) Wh/h
}

/// REC_ANR (996) – Ansagetexte / Announcements
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Announcement {
    pub basis_version: i64,    // decimal(9) P1
    pub anr_nr: u16,           // decimal(4) P2
    pub anr_kuerzel: Option<String>, // char(10)
    pub anr_text: Option<String>,    // char(200)
}

/// REC_ZNR (994) – Fahrziele / Destinations
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Destination {
    pub basis_version: i64,          // decimal(9) P1
    pub znr_nr: u16,                 // decimal(4) P2
    pub znr_kuerzel: Option<String>, // char(10)
    pub fahrerkurztext: Option<String>, // char(44)
    pub seitentext: Option<String>,     // char(160)
    pub znr_text: Option<String>,       // char(160)
    pub znr_code: Option<String>,       // char(68)
}

// ────────────────────────────────────────────────────────────────────────────
// Netzdaten  /  Network data
// ────────────────────────────────────────────────────────────────────────────

/// REC_SEL (299) – Streckenabschnitte / Links
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Link {
    pub basis_version: i64,  // decimal(9) P1
    pub bereich_nr: u8,      // decimal(3) P2
    pub onr_typ_nr: u8,      // decimal(2) P3
    pub ort_nr: i64,         // decimal(6) P4 – Anfangspunkt
    pub sel_ziel_typ: u8,    // decimal(2) P5
    pub sel_ziel: i64,       // decimal(6) P6 – Endpunkt
    pub sel_laenge: u32,     // decimal(5) Meter
}

/// REC_SEL_ZP (995) – Zwischenpunkte / Points on Link
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PointOnLink {
    pub basis_version: i64,   // decimal(9) P1
    pub bereich_nr: u8,       // decimal(3) P2
    pub onr_typ_nr: u8,       // decimal(2) P3
    pub ort_nr: i64,          // decimal(6) P4
    pub sel_ziel: i64,        // decimal(6) P6
    pub sel_ziel_typ: u8,     // decimal(2) P5
    pub zp_onr: i64,          // decimal(6) P8
    pub zp_typ: u8,           // decimal(2) P7
    pub sel_zp_laenge: Option<u32>, // decimal(5)
    pub zp_lfd_nr: Option<u16>,     // decimal(3)
}

/// MENGE_FGR (222) – Fahrzeitgruppen / Timing Groups
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TimingGroup {
    pub basis_version: i64,  // decimal(9) P1
    pub fgr_nr: i64,         // decimal(9) P2
    pub fgr_text: String,    // char(40)
    pub fgr_typ_nr: Option<u16>, // decimal(3)
}

/// ORT_HZTF (999) – Haltezeiten je Fahrzeitgruppe / Wait Times
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WaitTime {
    pub basis_version: i64, // decimal(9) P1
    pub fgr_nr: i64,        // decimal(9) P2
    pub onr_typ_nr: u8,     // decimal(2) P3
    pub ort_nr: i64,        // decimal(6) P4
    pub hp_hzt: u32,        // decimal(6) Sekunden
}

/// SEL_FZT_FELD (282) – Streckenfahrzeiten / Travel Times
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TravelTime {
    pub basis_version: i64,  // decimal(9) P1
    pub bereich_nr: u8,      // decimal(3) P2
    pub fgr_nr: i64,         // decimal(9) P3
    pub onr_typ_nr: u8,      // decimal(2) P4
    pub ort_nr: i64,         // decimal(6) P5
    pub sel_ziel: i64,       // decimal(6) P7
    pub sel_ziel_typ: u8,    // decimal(2) P6
    pub sel_fzt: u32,        // decimal(6) Sekunden
}

/// REC_UEB (225) – Überläuferfahrwege / Dead Runs
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DeadRun {
    pub basis_version: i64, // decimal(9) P1
    pub bereich_nr: u8,     // decimal(3) P2
    pub onr_typ_nr: u8,     // decimal(2) P3
    pub ort_nr: i64,        // decimal(6) P4
    pub ueb_ziel_typ: u8,   // decimal(2) P5
    pub ueb_ziel: i64,      // decimal(6) P6
    pub ueb_laenge: u32,    // decimal(6) Meter
}

/// UEB_FZT (247) – Überläuferfahrzeiten / Dead Run Times
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DeadRunTime {
    pub basis_version: i64, // decimal(9) P1
    pub bereich_nr: u8,     // decimal(3) P2
    pub fgr_nr: i64,        // decimal(9) P3
    pub onr_typ_nr: u8,     // decimal(2) P4
    pub ort_nr: i64,        // decimal(6) P5
    pub ueb_ziel_typ: u8,   // decimal(2) P6
    pub ueb_ziel: i64,      // decimal(6) P7
    pub ueb_fahrzeit: u32,  // decimal(6) Sekunden
}

// ────────────────────────────────────────────────────────────────────────────
// Liniendaten  /  Line data
// ────────────────────────────────────────────────────────────────────────────

/// LID_VERLAUF (246) – Linienverlauf / Route Sequence
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RouteSequence {
    pub basis_version: i64,       // decimal(9) P1
    pub li_nr: i64,               // decimal(6) P2
    pub str_li_var: String,       // char(6) P3
    pub li_lfd_nr: u16,           // decimal(3) P4 – Reihenfolge
    pub onr_typ_nr: u8,           // decimal(2)
    pub ort_nr: i64,              // decimal(6)
    pub znr_nr: Option<u16>,      // decimal(4)
    pub anr_nr: Option<u16>,      // decimal(4)
    pub einfangbereich: Option<u16>, // decimal(3)
    pub li_knoten: Option<bool>,     // boolean
    pub produktiv: Option<bool>,     // boolean
    pub einsteigeverbot: Option<bool>, // boolean
    pub aussteigeverbot: Option<bool>, // boolean
    pub innerortsverbot: Option<bool>, // boolean
    pub bedarfshalt: Option<bool>,     // boolean
}

/// REC_LID (226) – Linien / Lines
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Line {
    pub basis_version: i64,        // decimal(9) P1
    pub li_nr: i64,                // decimal(6) P2
    pub str_li_var: String,        // char(6) P3
    pub routen_nr: Option<u16>,    // decimal(4)
    pub li_ri_nr: Option<u8>,      // decimal(3) 1..2
    pub bereich_nr: Option<u8>,    // decimal(3)
    pub li_kuerzel: Option<String>,// char(6)
    pub lidname: Option<String>,   // char(40)
    pub routen_art: Option<u8>,    // decimal(2) 1..4
    pub linien_code: Option<u8>,   // decimal(2)
    pub linien_id: Option<String>, // char(128) – landesweit gültige LinienID
}

// ────────────────────────────────────────────────────────────────────────────
// Fahrplandaten  /  Timetable data
// ────────────────────────────────────────────────────────────────────────────

/// REC_FRT (715) – Fahrten / Journeys
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Journey {
    pub basis_version: i64,          // decimal(9) P1
    pub frt_fid: i64,                // decimal(10) P2 – Fahrt-ID
    pub frt_start: u32,              // decimal(6) Sekunden ab 0:00
    pub li_nr: i64,                  // decimal(6)
    pub tagesart_nr: u16,            // decimal(3)
    pub li_ku_nr: Option<u8>,        // decimal(6) Kursnummer
    pub fahrtart_nr: u8,             // decimal(2) 1..4
    pub fgr_nr: i64,                 // decimal(9)
    pub str_li_var: Option<String>,  // char(6)
    pub um_uid: Option<i64>,         // decimal(8) Umlauf-ID
    pub zugnr: Option<i64>,          // decimal(7)
    pub durchbi_frt_start: Option<bool>, // boolean
    pub durchbi_frt_ende: Option<bool>,  // boolean
    pub fahrt_bezeichner: Option<String>,// char(128) ExternalVehicleJourneyRef
    pub ziel_energie_menge: Option<u32>, // decimal(6) Wh
}

/// REC_FRT_HZT (308) – Fahrtabhängige Haltezeiten / Journey Wait Times
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct JourneyWaitTime {
    pub basis_version: i64, // decimal(9) P1
    pub frt_fid: i64,       // decimal(10) P2
    pub onr_typ_nr: u8,     // decimal(2) P3
    pub ort_nr: i64,        // decimal(6) P4
    pub frt_hzt_zeit: u32,  // decimal(6) Sekunden
}

/// REC_UMLAUF (310) – Fahrzeugumläufe / Blocks
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Block {
    pub basis_version: i64, // decimal(9) P1
    pub tagesart_nr: u16,   // decimal(3) P2
    pub um_uid: i64,        // decimal(8) P3
    pub anf_ort: i64,       // decimal(6) Anfangsort
    pub anf_onr_typ: u8,    // decimal(2)
    pub end_ort: Option<i64>,    // decimal(6) Endort
    pub end_onr_typ: Option<u8>, // decimal(2)
    pub fzg_typ_nr: Option<u16>, // decimal(3)
}

// ────────────────────────────────────────────────────────────────────────────
// Anschlussdaten  /  Transfer data
// ────────────────────────────────────────────────────────────────────────────

/// EINZELANSCHLUSS (432) – Anschlussdefinitionen / Journey Connections
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct JourneyConnection {
    pub basis_version: i64,     // decimal(9) P1
    pub einan_nr: i64,          // connection ID
    pub zub_frt_fid: i64,       // Feeder journey ID
    pub abb_frt_fid: i64,       // Fetcher journey ID
    pub zub_ort_ref_ort: Option<i64>,
    pub abb_ort_ref_ort: Option<i64>,
    pub tagesart_nr: Option<u16>,
    pub uebergangszeit: Option<u32>, // Sekunden
}

/// REC_UMS (232) – Anschlussüberwachungen / Interchanges
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Interchange {
    pub basis_version: i64,
    pub einan_nr: i64,
    pub ums_von: Option<i64>,
    pub ums_bis: Option<i64>,
    pub gueltig: Option<bool>,
}

// ────────────────────────────────────────────────────────────────────────────
// Elektromobilität  /  Electromobility
// ────────────────────────────────────────────────────────────────────────────

/// MENGE_BATTERIE_TYP (601)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BatteryType {
    pub basis_version: i64,
    pub batterie_typ_nr: u16,    // decimal(4) P2
    pub batterie_kapazitaet: Option<u32>, // Wh
    pub batterie_text: Option<String>,
}

/// LADE_VORGANG (607) – Ladevorgänge / Charging Processes
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChargingProcess {
    pub basis_version: i64,
    pub ladevorgang_id: i64,
    pub frt_fid: Option<i64>,
    pub tagesart_nr: Option<u16>,
    pub ladepunkt_id: Option<i64>,
    pub ladezeit: Option<u32>,    // Sekunden
    pub energiemenge: Option<u32>,// Wh
}

// ────────────────────────────────────────────────────────────────────────────
// Zentrales In-Memory Dataset
// ────────────────────────────────────────────────────────────────────────────

/// Das vollständige geparste VDV452-Dataset, bereit für JSON-Serialisierung
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VdvDataset {
    /// Erkannte Sprache: "de" oder "en"
    pub language: String,
    /// Metadaten aller gelesenen Dateien
    pub file_headers: Vec<FileHeader>,

    // Kalenderdaten
    pub base_versions_valid: Vec<BaseVersionValid>,
    pub base_versions: Vec<BaseVersion>,
    pub periods: Vec<Period>,
    pub day_types: Vec<DayType>,

    // Ortsdaten
    pub point_types: Vec<PointType>,
    pub stop_types: Vec<StopType>,
    pub stop_points: Vec<StopPoint>,
    pub activation_points: Vec<ActivationPoint>,
    pub stops: Vec<Stop>,

    // Betriebsdaten
    pub vehicles: Vec<Vehicle>,
    pub transport_companies: Vec<TransportCompany>,
    pub operating_departments: Vec<OperatingDepartment>,
    pub vehicle_types: Vec<VehicleType>,
    pub announcements: Vec<Announcement>,
    pub destinations: Vec<Destination>,

    // Netzdaten
    pub links: Vec<Link>,
    pub points_on_link: Vec<PointOnLink>,
    pub timing_groups: Vec<TimingGroup>,
    pub wait_times: Vec<WaitTime>,
    pub travel_times: Vec<TravelTime>,
    pub dead_runs: Vec<DeadRun>,
    pub dead_run_times: Vec<DeadRunTime>,

    // Liniendaten
    pub route_sequences: Vec<RouteSequence>,
    pub lines: Vec<Line>,

    // Fahrplandaten
    pub journeys: Vec<Journey>,
    pub journey_wait_times: Vec<JourneyWaitTime>,
    pub blocks: Vec<Block>,

    // Anschlussdaten
    pub journey_connections: Vec<JourneyConnection>,
    pub interchanges: Vec<Interchange>,

    // Elektromobilität
    pub battery_types: Vec<BatteryType>,
    pub charging_processes: Vec<ChargingProcess>,
}

impl VdvDataset {
    pub fn new(language: impl Into<String>) -> Self {
        Self {
            language: language.into(),
            ..Default::default()
        }
    }

    /// Kompakte Statistik für das Frontend
    pub fn summary(&self) -> serde_json::Value {
        serde_json::json!({
            "language": self.language,
            "files_parsed": self.file_headers.len(),
            "stops": self.stops.len(),
            "lines": self.lines.len(),
            "journeys": self.journeys.len(),
            "blocks": self.blocks.len(),
            "route_sequences": self.route_sequences.len(),
            "timing_groups": self.timing_groups.len(),
            "day_types": self.day_types.len(),
        })
    }
}
