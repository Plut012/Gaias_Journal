//! Tauri commands for the species identification flow.

use crate::db::observation::{get_observation, link_species};
use crate::db::relationship::{get_all_species_with_observations, insert_relationship, relationship_exists};
use crate::db::schema::{IdentificationResult, Species, SpeciesMatch};
use crate::db::species::upsert_species;
use crate::services::ecology::{find_matching_relationships, load_common_relationships};
use crate::services::identification::identify_from_photo;
use crate::services::sync_queue::enqueue;
use crate::AppState;
use tauri::State;

type CommandResult<T> = Result<T, String>;

/// Identify species in a captured photo by sending it to the iNaturalist CV API.
/// Extracts data from the DB synchronously, then performs the async HTTP call.
#[tauri::command]
pub async fn identify_species(
    observation_id: i64,
    state: State<'_, AppState>,
) -> CommandResult<IdentificationResult> {
    // Extract what we need from the DB before any async work so the lock
    // is not held across an await point.
    let (photo_path, lat, lon) = {
        let guard = state
            .conn
            .lock()
            .map_err(|e| format!("State lock poisoned: {e}"))?;
        let conn = guard
            .as_ref()
            .ok_or_else(|| "Database not initialized. Call init_database first.".to_string())?;
        let obs = get_observation(conn, observation_id)
            .map_err(|e| format!("Failed to fetch observation: {e}"))?;
        (obs.photo_path, obs.latitude, obs.longitude)
    }; // mutex guard dropped here

    let matches = identify_from_photo(&photo_path, lat, lon)
        .await
        .map_err(|e| format!("Identification failed: {e}"))?;

    Ok(IdentificationResult {
        matches,
        observation_id,
    })
}

/// Confirm a species match: upsert the species record and link it to the observation.
#[tauri::command]
pub fn confirm_identification(
    observation_id: i64,
    species_match: SpeciesMatch,
    state: State<'_, AppState>,
) -> CommandResult<Species> {
    let guard = state
        .conn
        .lock()
        .map_err(|e| format!("State lock poisoned: {e}"))?;
    let conn = guard
        .as_ref()
        .ok_or_else(|| "Database not initialized. Call init_database first.".to_string())?;

    let species = upsert_species(conn, &species_match)
        .map_err(|e| format!("Failed to upsert species: {e}"))?;

    link_species(conn, observation_id, species.id)
        .map_err(|e| format!("Failed to link species to observation: {e}"))?;

    // Auto-check for known ecological relationships with existing journal species.
    // Best-effort — don't fail the confirmation if this fails.
    if let Ok(all_species) = get_all_species_with_observations(conn) {
        let existing: Vec<Species> = all_species.into_iter().map(|(s, _)| s).collect();
        let common_rels = load_common_relationships();
        let matches = find_matching_relationships(&species, &existing, &common_rels);
        for (a_id, b_id, rel_type, _label) in matches {
            if let Ok(false) = relationship_exists(conn, a_id, b_id, &rel_type) {
                let _ = insert_relationship(conn, a_id, b_id, &rel_type, "reference");
            }
        }
    }

    Ok(species)
}

/// Queue an identification for later processing when the device is offline.
#[tauri::command]
pub fn queue_identification(
    observation_id: i64,
    state: State<'_, AppState>,
) -> CommandResult<()> {
    let guard = state
        .conn
        .lock()
        .map_err(|e| format!("State lock poisoned: {e}"))?;
    let conn = guard
        .as_ref()
        .ok_or_else(|| "Database not initialized. Call init_database first.".to_string())?;

    enqueue(conn, "identify", &observation_id.to_string())
        .map_err(|e| format!("Failed to queue identification: {e}"))?;

    Ok(())
}
