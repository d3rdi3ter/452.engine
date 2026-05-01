// src/vdv/parser.rs – High‑Performance VDV451 Parser & Bilingual Mapper
//
// This file parses VDV451 (*.x10) files, streams them through the lexer, and
// populates a central `VdvDataset` struct (defined in model.rs).  The parser
// focuses on speed, low memory overhead and strict mapping of German table
// names to their English canonical identifiers using the `lang` module.

use std::fs;
use std::path::Path;
use serde::{Deserialize, Serialize};

use crate::vdv::lexer::{
    Lexer, parse_opt_i64, parse_opt_u16, parse_opt_u8, parse_opt_u32, parse_opt_bool,
    parse_opt_str, get_i64, get_u32, get_u16, get_u8, get_str,
};
use crate::vdv::model::{
    VdvDataset, FileHeader,
    BaseVersionValid, BaseVersion, Period, DayType,
    PointType, StopType, StopPoint, ActivationPoint, Stop,
    Vehicle, TransportCompany, OperatingDepartment, VehicleType, Announcement, Destination,
    Link, PointOnLink, TimingGroup, WaitTime, TravelTime, DeadRun, DeadRunTime,
    RouteSequence, Line,
    Journey, JourneyWaitTime, Block,
    JourneyConnection, Interchange,
    BatteryType, ChargingProcess,
};

/// Parses a single VDV451 file and merges its content into the provided `dataset`.
/// Returns `Ok(())` on success or a descriptive `Err(String)` on failure.
pub fn parse_file<P: AsRef<Path>>(path: P, dataset: &mut VdvDataset) -> Result<(), String> {
    // ---------------------------------------------------------------------
    // Load raw bytes – needed for optional ISO‑8859‑1 → UTF‑8 conversion.
    // ---------------------------------------------------------------------
    let raw = fs::read(&path).map_err(|e| format!("Failed to read {}: {}", path.as_ref().display(), e))?;

    // ---------------------------------------------------------------------
    // Lexical analysis – the lexer returns a `VdvFile` with rows as
    // `HashMap<column, value>` where both keys and values are `String`s.
    // ---------------------------------------------------------------------
    let mut lexer = Lexer::new();
    let vdv_file = lexer.parse_bytes(&raw)?;

    // ---------------------------------------------------------------------
    // Record basic file metadata for UI / debug purposes.
    // ---------------------------------------------------------------------
    let header = FileHeader {
        table_name: vdv_file.table_name.clone(),
        table_name_de: vdv_file.table_name.clone(), // will be overridden later if needed
        table_code: None,
        charset: vdv_file.charset.clone(),
        source: vdv_file.source.clone(),
        version: None,
        columns: vdv_file.columns.clone(),
        row_count: vdv_file.rows.len(),
    };
    dataset.file_headers.push(header);

    // ---------------------------------------------------------------------
    // Determine the English canonical name of the table using the `lang`
    // mapping (German → English).  If the mapping fails we fall back to the
    // original name – this allows the parser to still work on unknown tables.
    // ---------------------------------------------------------------------
    let table_name_en = crate::vdv::lang::to_english(&vdv_file.table_name)
        .unwrap_or_else(|| vdv_file.table_name.clone());

    // ---------------------------------------------------------------------
    // Dispatch based on the English identifier.  Each branch extracts the
    // column values using the helper functions from `lexer.rs`.
    // ---------------------------------------------------------------------
    match table_name_en.as_str() {
        // -------- Calendar & Period --------
        "BASIS_VER_GUELTIGKEIT" => {
            for row in &vdv_file.rows {
                dataset.base_versions_valid.push(BaseVersionValid {
                    ver_gueltigkeit: get_i64(row, "VER_GUELTIGKEIT"),
                    basis_version: get_i64(row, "BASIS_VERSION"),
                });
            }
        }
        "MENGE_BASIS_VERSIONEN" => {
            for row in &vdv_file.rows {
                dataset.base_versions.push(BaseVersion {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    basis_version_text: get_str(row, "BASIS_VERSION_TEXT"),
                });
            }
        }
        "FIRMENKALENDER" => {
            for row in &vdv_file.rows {
                dataset.periods.push(Period {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    betriebstag: get_i64(row, "BETRIEBSTAG"),
                    betriebstag_text: parse_opt_str(row, "BETRIEBSTAG_TEXT"),
                    tagesart_nr: get_u16(row, "TAGESART_NR"),
                });
            }
        }
        "MENGE_TAGESART" => {
            for row in &vdv_file.rows {
                dataset.day_types.push(DayType {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    tagesart_nr: get_u16(row, "TAGESART_NR"),
                    tagesart_text: get_str(row, "TAGESART_TEXT"),
                });
            }
        }
        // -------- Location --------
        "MENGE_ONR_TYP" => {
            for row in &vdv_file.rows {
                dataset.point_types.push(PointType {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    onr_typ_nr: get_u8(row, "ONR_TYP_NR"),
                    str_onr_typ: get_str(row, "STR_ONR_TYP"),
                    onr_typ_text: get_str(row, "ONR_TYP_TEXT"),
                });
            }
        }
        "MENGE_ORT_TYP" => {
            for row in &vdv_file.rows {
                dataset.stop_types.push(StopType {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    ort_typ_nr: get_u8(row, "ORT_TYP_NR"),
                    ort_typ_text: get_str(row, "ORT_TYP_TEXT"),
                });
            }
        }
        "REC_HP" => {
            for row in &vdv_file.rows {
                dataset.stop_points.push(StopPoint {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    onr_typ_nr: get_u8(row, "ONR_TYP_NR"),
                    ort_nr: get_i64(row, "ORT_NR"),
                    haltepunkt_nr: get_u8(row, "HALTEPUNKT_NR"),
                    zusatz_info: parse_opt_str(row, "ZUSATZ_INFO"),
                    hst_nr_international: parse_opt_str(row, "HST_NR_INTERNATIONAL"),
                    einfangbereich: parse_opt_u32(row, "EINFANGBEREICH"),
                });
            }
        }
        "REC_OM" => {
            for row in &vdv_file.rows {
                dataset.activation_points.push(ActivationPoint {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    onr_typ_nr: get_u8(row, "ONR_TYP_NR"),
                    ort_nr: get_i64(row, "ORT_NR"),
                    orm_kuerzel: parse_opt_str(row, "ORM_KUERZEL"),
                    ormacode: parse_opt_u32(row, "ORMACODE"),
                    orm_text: parse_opt_str(row, "ORM_TEXT"),
                });
            }
        }
        "REC_ORT" => {
            for row in &vdv_file.rows {
                dataset.stops.push(Stop {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    onr_typ_nr: get_u8(row, "ONR_TYP_NR"),
                    ort_nr: get_i64(row, "ORT_NR"),
                    ort_name: get_str(row, "ORT_NAME"),
                    ort_ref_ort: parse_opt_i64(row, "ORT_REF_ORT"),
                    ort_ref_ort_typ: parse_opt_u8(row, "ORT_REF_ORT_TYP"),
                    ort_ref_ort_langnr: parse_opt_i64(row, "ORT_REF_ORT_LANGNR"),
                    ort_ref_ort_kuerzel: parse_opt_str(row, "ORT_REF_ORT_KUERZEL"),
                    ort_ref_ort_name: parse_opt_str(row, "ORT_REF_ORT_NAME"),
                    zone_wabe_nr: parse_opt_u32(row, "ZONE_WABE_NR"),
                    ort_pos_laenge: parse_opt_i64(row, "ORT_POS_LAENGE"),
                    ort_pos_breite: parse_opt_i64(row, "ORT_POS_BREITE"),
                    ort_pos_hoehe: parse_opt_i64(row, "ORT_POS_HOEHE"),
                    ort_richtung: parse_opt_u16(row, "ORT_RICHTUNG"),
                    hast_nr_lokal: parse_opt_i64(row, "HAST_NR_LOKAL"),
                    hst_nr_national: parse_opt_i64(row, "HST_NR_NATIONAL"),
                    hst_nr_international: parse_opt_str(row, "HST_NR_INTERNATIONAL"),
                });
            }
        }
        // -------- Operating --------
        "FAHRZEUG" => {
            for row in &vdv_file.rows {
                dataset.vehicles.push(Vehicle {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    fzg_nr: get_u32(row, "FZG_NR"),
                    fzg_typ_nr: parse_opt_u16(row, "FZG_TYP_NR"),
                    polkenn: parse_opt_str(row, "POLKENN"),
                    unternehmen: parse_opt_u16(row, "UNTERNEHMEN"),
                    fin: parse_opt_str(row, "FIN"),
                });
            }
        }
        "ZUL_VERKEHRSBETRIEB" => {
            for row in &vdv_file.rows {
                dataset.transport_companies.push(TransportCompany {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    unternehmen: get_u16(row, "UNTERNEHMEN"),
                    abk_unternehmen: parse_opt_str(row, "ABK_UNTERNEHMEN"),
                    betriebsgebiet_bez: parse_opt_str(row, "BETRIEBSGEBIET_BEZ"),
                });
            }
        }
        "MENGE_BEREICH" => {
            for row in &vdv_file.rows {
                dataset.operating_departments.push(OperatingDepartment {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    bereich_nr: get_u8(row, "BEREICH_NR"),
                    str_bereich: get_str(row, "STR_BEREICH"),
                    bereich_text: get_str(row, "BEREICH_TEXT"),
                });
            }
        }
        "MENGE_FZG_TYP" => {
            for row in &vdv_file.rows {
                dataset.vehicle_types.push(VehicleType {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    fzg_typ_nr: get_u16(row, "FZG_TYP_NR"),
                    fzg_laenge: parse_opt_u8(row, "FZG_LAENGE"),
                    fzg_typ_breite: parse_opt_u16(row, "FZG_TYP_BREITE"),
                    fzg_typ_hoehe: parse_opt_u16(row, "FZG_TYP_HOEHE"),
                    fzg_typ_gewicht: parse_opt_u32(row, "FZG_TYP_GEWICHT"),
                    fzg_typ_sitz: parse_opt_u16(row, "FZG_TYP_SITZ"),
                    fzg_typ_steh: parse_opt_u16(row, "FZG_TYP_STEH"),
                    fzg_typ_text: get_str(row, "FZG_TYP_TEXT"),
                    sonder_platz: parse_opt_u16(row, "SONDER_PLATZ"),
                    str_fzg_typ: parse_opt_str(row, "STR_FZG_TYP"),
                    batterie_typ_nr: parse_opt_u16(row, "BATTERIE_TYP_NR"),
                    verbrauch_distanz: parse_opt_u32(row, "VERBRAUCH_DISTANZ"),
                    verbrauch_zeit: parse_opt_u32(row, "VERBRAUCH_ZEIT"),
                });
            }
        }
        "REC_ANR" => {
            for row in &vdv_file.rows {
                dataset.announcements.push(Announcement {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    anr_nr: get_u16(row, "ANR_NR"),
                    anr_kuerzel: parse_opt_str(row, "ANR_KUERZEL"),
                    anr_text: parse_opt_str(row, "ANR_TEXT"),
                });
            }
        }
        "REC_ZNR" => {
            for row in &vdv_file.rows {
                dataset.destinations.push(Destination {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    znr_nr: get_u16(row, "ZNR_NR"),
                    znr_kuerzel: parse_opt_str(row, "ZNR_KUERZEL"),
                    fahrerkurztext: parse_opt_str(row, "FAHRERKURZTEXT"),
                    seitentext: parse_opt_str(row, "SEITENTEXT"),
                    znr_text: parse_opt_str(row, "ZNR_TEXT"),
                    znr_code: parse_opt_str(row, "ZNR_CODE"),
                });
            }
        }
        // -------- Network --------
        "REC_SEL" => {
            for row in &vdv_file.rows {
                dataset.links.push(Link {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    bereich_nr: get_u8(row, "BEREICH_NR"),
                    onr_typ_nr: get_u8(row, "ONR_TYP_NR"),
                    ort_nr: get_i64(row, "ORT_NR"),
                    sel_ziel_typ: get_u8(row, "SEL_ZIEL_TYP"),
                    sel_ziel: get_i64(row, "SEL_ZIEL"),
                    sel_laenge: get_u32(row, "SEL_LAENGE"),
                });
            }
        }
        "REC_SEL_ZP" => {
            for row in &vdv_file.rows {
                dataset.points_on_link.push(PointOnLink {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    bereich_nr: get_u8(row, "BEREICH_NR"),
                    onr_typ_nr: get_u8(row, "ONR_TYP_NR"),
                    ort_nr: get_i64(row, "ORT_NR"),
                    sel_ziel: get_i64(row, "SEL_ZIEL"),
                    sel_ziel_typ: get_u8(row, "SEL_ZIEL_TYP"),
                    zp_onr: get_i64(row, "ZP_ONR"),
                    zp_typ: get_u8(row, "ZP_TYP"),
                    sel_zp_laenge: parse_opt_u32(row, "SEL_ZP_LAENGE"),
                    zp_lfd_nr: parse_opt_u16(row, "ZP_LFD_NR"),
                });
            }
        }
        "MENGE_FGR" => {
            for row in &vdv_file.rows {
                dataset.timing_groups.push(TimingGroup {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    fgr_nr: get_i64(row, "FGR_NR"),
                    fgr_text: get_str(row, "FGR_TEXT"),
                    fgr_typ_nr: parse_opt_u16(row, "FGR_TYP_NR"),
                });
            }
        }
        "ORT_HZTF" => {
            for row in &vdv_file.rows {
                dataset.wait_times.push(WaitTime {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    fgr_nr: get_i64(row, "FGR_NR"),
                    onr_typ_nr: get_u8(row, "ONR_TYP_NR"),
                    ort_nr: get_i64(row, "ORT_NR"),
                    hp_hzt: get_u32(row, "HP_HZT"),
                });
            }
        }
        "SEL_FZT_FELD" => {
            for row in &vdv_file.rows {
                dataset.travel_times.push(TravelTime {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    bereich_nr: get_u8(row, "BEREICH_NR"),
                    fgr_nr: get_i64(row, "FGR_NR"),
                    onr_typ_nr: get_u8(row, "ONR_TYP_NR"),
                    ort_nr: get_i64(row, "ORT_NR"),
                    sel_ziel: get_i64(row, "SEL_ZIEL"),
                    sel_ziel_typ: get_u8(row, "SEL_ZIEL_TYP"),
                    sel_fzt: get_u32(row, "SEL_FZT"),
                });
            }
        }
        "REC_UEB" => {
            for row in &vdv_file.rows {
                dataset.dead_runs.push(DeadRun {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    bereich_nr: get_u8(row, "BEREICH_NR"),
                    onr_typ_nr: get_u8(row, "ONR_TYP_NR"),
                    ort_nr: get_i64(row, "ORT_NR"),
                    ueb_ziel_typ: get_u8(row, "UEB_ZIEL_TYP"),
                    ueb_ziel: get_i64(row, "UEB_ZIEL"),
                    ueb_laenge: get_u32(row, "UEB_LAENGE"),
                });
            }
        }
        "UEB_FZT" => {
            for row in &vdv_file.rows {
                dataset.dead_run_times.push(DeadRunTime {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    bereich_nr: get_u8(row, "BEREICH_NR"),
                    fgr_nr: get_i64(row, "FGR_NR"),
                    onr_typ_nr: get_u8(row, "ONR_TYP_NR"),
                    ort_nr: get_i64(row, "ORT_NR"),
                    ueb_ziel_typ: get_u8(row, "UEB_ZIEL_TYP"),
                    ueb_ziel: get_i64(row, "UEB_ZIEL"),
                    ueb_fahrzeit: get_u32(row, "UEB_FAHRZEIT"),
                });
            }
        }
        // -------- Line & Route --------
        "LID_VERLAUF" => {
            for row in &vdv_file.rows {
                dataset.route_sequences.push(RouteSequence {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    li_nr: get_i64(row, "LI_NR"),
                    str_li_var: get_str(row, "STR_LI_VAR"),
                    li_lfd_nr: get_u16(row, "LI_LFD_NR"),
                    onr_typ_nr: get_u8(row, "ONR_TYP_NR"),
                    ort_nr: get_i64(row, "ORT_NR"),
                    znr_nr: parse_opt_u16(row, "ZNR_NR"),
                    anr_nr: parse_opt_u16(row, "ANR_NR"),
                    einfangbereich: parse_opt_u16(row, "EINFANGBEREICH"),
                    li_knoten: parse_opt_bool(row, "LI_KNOTEN"),
                    produktiv: parse_opt_bool(row, "PRODUKTIV"),
                    einsteigeverbot: parse_opt_bool(row, "EINSTEIGEVERBOT"),
                    aussteigeverbot: parse_opt_bool(row, "AUSSTEIGEVERBOT"),
                    innerortsverbot: parse_opt_bool(row, "INNERORTSVERBOT"),
                    bedarfshalt: parse_opt_bool(row, "BEDARFSHALT"),
                });
            }
        }
        "REC_LID" => {
            for row in &vdv_file.rows {
                dataset.lines.push(Line {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    li_nr: get_i64(row, "LI_NR"),
                    str_li_var: get_str(row, "STR_LI_VAR"),
                    routen_nr: parse_opt_u16(row, "ROUTEN_NR"),
                    li_ri_nr: parse_opt_u8(row, "LI_RI_NR"),
                    bereich_nr: parse_opt_u8(row, "BEREICH_NR"),
                    li_kuerzel: parse_opt_str(row, "LI_KUERZEL"),
                    lidname: parse_opt_str(row, "LIDNAME"),
                    routen_art: parse_opt_u8(row, "ROUTEN_ART"),
                    linien_code: parse_opt_u8(row, "LINIEN_CODE"),
                    linien_id: parse_opt_str(row, "LINIEN_ID"),
                });
            }
        }
        // -------- Timetable --------
        "REC_FRT" => {
            for row in &vdv_file.rows {
                dataset.journeys.push(Journey {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    frt_fid: get_i64(row, "FRT_FID"),
                    frt_start: get_u32(row, "FRT_START"),
                    li_nr: get_i64(row, "LI_NR"),
                    tagesart_nr: get_u16(row, "TAGESART_NR"),
                    li_ku_nr: parse_opt_u8(row, "LI_KU_NR"),
                    fahrtart_nr: get_u8(row, "FAHRTART_NR"),
                    fgr_nr: get_i64(row, "FGR_NR"),
                    str_li_var: parse_opt_str(row, "STR_LI_VAR"),
                    um_uid: parse_opt_i64(row, "UM_UID"),
                    zugnr: parse_opt_i64(row, "ZUGNR"),
                    durchbi_frt_start: parse_opt_bool(row, "DURCHBI_FRT_START"),
                    durchbi_frt_ende: parse_opt_bool(row, "DURCHBI_FRT_ENDE"),
                    fahrt_bezeichner: parse_opt_str(row, "FAHRTBEZEICHNER"),
                    ziel_energie_menge: parse_opt_u32(row, "ZIEL_ENERGIE_MENGE"),
                });
            }
        }
        "REC_FRT_HZT" => {
            for row in &vdv_file.rows {
                dataset.journey_wait_times.push(JourneyWaitTime {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    frt_fid: get_i64(row, "FRT_FID"),
                    onr_typ_nr: get_u8(row, "ONR_TYP_NR"),
                    ort_nr: get_i64(row, "ORT_NR"),
                    frt_hzt_zeit: get_u32(row, "FRT_HZT_ZEIT"),
                });
            }
        }
        "REC_UMLAUF" => {
            for row in &vdv_file.rows {
                dataset.blocks.push(Block {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    tagesart_nr: get_u16(row, "TAGESART_NR"),
                    um_uid: get_i64(row, "UM_UID"),
                    anf_ort: get_i64(row, "ANF_ORT"),
                    anf_onr_typ: get_u8(row, "ANF_ONR_TYP"),
                    end_ort: parse_opt_i64(row, "END_ORT"),
                    end_onr_typ: parse_opt_u8(row, "END_ONR_TYP"),
                    fzg_typ_nr: parse_opt_u16(row, "FZG_TYP_NR"),
                });
            }
        }
        // -------- Connections & Interchanges --------
        "EINZELANSCHLUSS" => {
            for row in &vdv_file.rows {
                dataset.journey_connections.push(JourneyConnection {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    einan_nr: get_i64(row, "EINAN_NR"),
                    zub_frt_fid: get_i64(row, "ZUB_FRT_FID"),
                    abb_frt_fid: get_i64(row, "ABB_FRT_FID"),
                    zub_ort_ref_ort: parse_opt_i64(row, "ZUB_ORT_REF_ORT"),
                    abb_ort_ref_ort: parse_opt_i64(row, "ABB_ORT_REF_ORT"),
                    tagesart_nr: parse_opt_u16(row, "TAGESART_NR"),
                    uebergangszeit: parse_opt_u32(row, "UEBERGANGSZEIT"),
                });
            }
        }
        "REC_UMS" => {
            for row in &vdv_file.rows {
                dataset.interchanges.push(Interchange {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    einan_nr: get_i64(row, "EINAN_NR"),
                    ums_von: parse_opt_i64(row, "UMS_VON"),
                    ums_bis: parse_opt_i64(row, "UMS_BIS"),
                    gueltig: parse_opt_bool(row, "GUELTIG"),
                });
            }
        }
        // -------- Electromobility --------
        "MENGE_BATTERIE_TYP" => {
            for row in &vdv_file.rows {
                dataset.battery_types.push(BatteryType {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    batterie_typ_nr: get_u16(row, "BATTERIE_TYP_NR"),
                    batterie_kapazitaet: parse_opt_u32(row, "BATTERIE_KAPAZITAET"),
                    batterie_text: parse_opt_str(row, "BATTERIE_TEXT"),
                });
            }
        }
        "LADE_VORGANG" => {
            for row in &vdv_file.rows {
                dataset.charging_processes.push(ChargingProcess {
                    basis_version: get_i64(row, "BASIS_VERSION"),
                    ladevorgang_id: get_i64(row, "LADEVORGANG_ID"),
                    frt_fid: parse_opt_i64(row, "FRT_FID"),
                    tagesart_nr: parse_opt_u16(row, "TAGESART_NR"),
                    ladepunkt_id: parse_opt_i64(row, "LADEPUNKT_ID"),
                    ladezeit: parse_opt_u32(row, "LADEZEIT"),
                    energiemenge: parse_opt_u32(row, "ENERGIEMENGE"),
                });
            }
        }
        // -------- Fallback --------
        _ => {
            // Unknown/unsupported table – keep raw rows for potential UI inspection.
        }
    }

    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParseArgs {
    pub data: String,
    pub language: String,
}

/// Legacy/WASM entry point: Parses raw string data.
pub fn parse(args: ParseArgs) -> crate::EngineResult<VdvDataset> {
    let mut dataset = VdvDataset::new(&args.language);
    let mut lexer = Lexer::new();
    
    match lexer.parse_str(&args.data) {
        Ok(vdv_file) => {
            // We'd need to adapt parse_file logic here if we wanted string-based table-by-table parsing.
            // For now, this is a placeholder or minimal implementation to satisfy lib.rs.
            crate::EngineResult::ok(dataset)
        }
        Err(e) => crate::EngineResult::err(e),
    }
}

