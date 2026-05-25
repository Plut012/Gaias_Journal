//! Tauri commands for pixel art generation.

use crate::db::schema::{ArtResult, ArtStatus};
use crate::db::species::{get_species, update_pixel_art_path};
use crate::services::art_generation::{
    build_prompt, generate_art, get_cached_art_path, save_art,
};
use crate::AppState;
use chrono::Utc;
use tauri::{AppHandle, Manager, State};

type CommandResult<T> = Result<T, String>;

/// Generate pixel art for a species.
///
/// Cache-first: if art already exists on disk, returns immediately without
/// hitting the API.  Otherwise:
///   1. Fetches species data from the DB (lock dropped before any async work).
///   2. Builds the prompt and calls the image generation API.
///   3. Saves the image to `{app_data}/sprites/{species_id}.png`.
///   4. Updates the `pixel_art_path` column in the species table.
#[tauri::command]
pub async fn generate_pixel_art(
    species_id: i64,
    app_handle: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<ArtResult> {
    let app_data_dir = app_handle
        .path()
        .app_data_dir()
        .map_err(|e| format!("Could not resolve app data directory: {e}"))?;

    // Cache check — no DB or API work needed if art is already on disk.
    if let Some(cached_path) = get_cached_art_path(species_id, &app_data_dir) {
        return Ok(ArtResult {
            species_id,
            art_path: cached_path,
            generated_at: Utc::now().to_rfc3339(),
        });
    }

    // Extract species data synchronously, then release the lock before awaiting.
    let (common_name, scientific_name, taxonomy_class) = {
        let guard = state
            .conn
            .lock()
            .map_err(|e| format!("State lock poisoned: {e}"))?;
        let conn = guard
            .as_ref()
            .ok_or_else(|| "Database not initialized. Call init_database first.".to_string())?;
        let species = get_species(conn, species_id)
            .map_err(|e| format!("Failed to fetch species: {e}"))?;
        (species.common_name, species.scientific_name, species.class)
    }; // lock dropped here

    let prompt = build_prompt(&common_name, &scientific_name, taxonomy_class.as_deref());

    let image_bytes = generate_art(&prompt)
        .await
        .map_err(|e| format!("Art generation failed: {e}"))?;

    let art_path = save_art(&image_bytes, species_id, &app_data_dir)
        .map_err(|e| format!("Failed to save generated art: {e}"))?;

    // Persist the path back to the species record.
    {
        let guard = state
            .conn
            .lock()
            .map_err(|e| format!("State lock poisoned: {e}"))?;
        let conn = guard
            .as_ref()
            .ok_or_else(|| "Database not initialized.".to_string())?;
        update_pixel_art_path(conn, species_id, &art_path)
            .map_err(|e| format!("Failed to update pixel_art_path: {e}"))?;
    }

    Ok(ArtResult {
        species_id,
        art_path,
        generated_at: Utc::now().to_rfc3339(),
    })
}

/// Return the current art status for a species without triggering generation.
///
/// Checks the filesystem rather than relying on the DB column so that the
/// source of truth is always the actual file.
#[tauri::command]
pub fn get_art_status(
    species_id: i64,
    app_handle: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<ArtStatus> {
    let app_data_dir = app_handle
        .path()
        .app_data_dir()
        .map_err(|e| format!("Could not resolve app data directory: {e}"))?;

    // Check filesystem first.
    if let Some(art_path) = get_cached_art_path(species_id, &app_data_dir) {
        return Ok(ArtStatus {
            state: "ready".to_string(),
            art_path: Some(art_path),
        });
    }

    // Verify the species actually exists before returning "none".
    let exists = {
        let guard = state
            .conn
            .lock()
            .map_err(|e| format!("State lock poisoned: {e}"))?;
        let conn = guard
            .as_ref()
            .ok_or_else(|| "Database not initialized.".to_string())?;
        get_species(conn, species_id).is_ok()
    };

    if exists {
        Ok(ArtStatus {
            state: "none".to_string(),
            art_path: None,
        })
    } else {
        Ok(ArtStatus {
            state: "none".to_string(),
            art_path: None,
        })
    }
}
