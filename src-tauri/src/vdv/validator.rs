use rayon::prelude::*;
use std::collections::HashSet;
use serde::{Deserialize, Serialize};
use crate::vdv::model::VdvDataset;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationError {
    pub entity: String,
    pub id: String,
    pub message: String,
    pub severity: String, // "Error", "Warning", "Info"
}

pub type ValidationResult = Vec<ValidationError>;

/// Orchestrates all validation routines using parallel processing.
pub fn validate_dataset(dataset: &VdvDataset) -> ValidationResult {
    let mut all_errors = Vec::new();

    // 1. Line-in-Journey Check
    all_errors.extend(check_journey_line_fk(dataset));

    // 2. RouteSequence references Stop/StopPoint
    all_errors.extend(check_route_sequence_refs(dataset));

    // 3. Orphaned Journeys (not assigned to a block)
    all_errors.extend(check_orphan_journeys(dataset));

    // 4. Orphaned Blocks (no journeys assigned)
    all_errors.extend(check_orphan_blocks(dataset));

    all_errors
}

/// Verifies that every Journey's line number (li_nr) exists in the Lines array.
fn check_journey_line_fk(dataset: &VdvDataset) -> ValidationResult {
    let line_ids: HashSet<i64> = dataset.lines.par_iter().map(|l| l.li_nr).collect();

    dataset.journeys.par_iter()
        .filter(|j| !line_ids.contains(&j.li_nr))
        .map(|j| ValidationError {
            entity: "Journey".to_string(),
            id: j.frt_fid.to_string(),
            message: format!("Referenced Line {} does not exist in Lines table.", j.li_nr),
            severity: "Error".to_string(),
        })
        .collect()
}

/// Ensures each RouteSequence point references a valid Stop or StopPoint.
fn check_route_sequence_refs(dataset: &VdvDataset) -> ValidationResult {
    // Collect Stop IDs (ort_nr)
    let stop_ids: HashSet<i64> = dataset.stops.par_iter().map(|s| s.ort_nr).collect();
    
    // Collect StopPoint IDs (ort_nr, haltepunkt_nr)
    let stop_point_ids: HashSet<(i64, u8)> = dataset.stop_points.par_iter()
        .map(|sp| (sp.ort_nr, sp.haltepunkt_nr))
        .collect();

    dataset.route_sequences.par_iter()
        .filter(|rs| {
            // Check if it exists as a Stop or as a specific StopPoint
            !stop_ids.contains(&rs.ort_nr) && !stop_point_ids.contains(&(rs.ort_nr, 0 /* usually 0 for general stop */))
        })
        .map(|rs| ValidationError {
            entity: "RouteSequence".to_string(),
            id: format!("{}-{}-{}", rs.li_nr, rs.str_li_var, rs.li_lfd_nr),
            message: format!("Referenced Stop/Point {} does not exist.", rs.ort_nr),
            severity: "Error".to_string(),
        })
        .collect()
}

/// Reports journeys that are not assigned to any block (um_uid is None or invalid).
fn check_orphan_journeys(dataset: &VdvDataset) -> ValidationResult {
    let block_ids: HashSet<i64> = dataset.blocks.par_iter().map(|b| b.um_uid).collect();

    dataset.journeys.par_iter()
        .filter(|j| {
            match j.um_uid {
                None => true,
                Some(uid) => !block_ids.contains(&uid),
            }
        })
        .map(|j| ValidationError {
            entity: "Journey".to_string(),
            id: j.frt_fid.to_string(),
            message: "Journey is not assigned to a valid Block (orphaned).".to_string(),
            severity: "Warning".to_string(),
        })
        .collect()
}

/// Reports blocks that have no journeys assigned to them.
fn check_orphan_blocks(dataset: &VdvDataset) -> ValidationResult {
    let assigned_block_ids: HashSet<i64> = dataset.journeys.par_iter()
        .filter_map(|j| j.um_uid)
        .collect();

    dataset.blocks.par_iter()
        .filter(|b| !assigned_block_ids.contains(&b.um_uid))
        .map(|b| ValidationError {
            entity: "Block".to_string(),
            id: b.um_uid.to_string(),
            message: "Block has no journeys assigned to it (orphaned).".to_string(),
            severity: "Info".to_string(),
        })
        .collect()
}
