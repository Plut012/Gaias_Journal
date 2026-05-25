//! Tauri commands for the photo capture flow.
//!
//! Desktop workflow:
//!   1. Frontend opens a file-picker via the dialog plugin, then calls
//!      `save_photo_from_path` with the chosen path.
//!   2. Frontend calls `get_location` — always returns None on desktop.
//!   3. Frontend calls `save_capture` with photo + optional location —
//!      inserts a pending observation into SQLite and returns its row ID.

use crate::db::observation::insert_pending_observation;
use crate::db::schema::{GeoLocation, PhotoData};
use crate::services::camera::save_photo;
use crate::services::location::get_current_location;
use crate::AppState;
use std::path::Path;
use tauri::{AppHandle, Manager, State};

type CommandResult<T> = Result<T, String>;

/// Copy a photo from the given source path into the app data photos directory.
/// Called by the frontend after the user picks a file via the dialog plugin.
#[tauri::command]
pub fn save_photo_from_path(
    source_path: String,
    app_handle: AppHandle,
) -> CommandResult<PhotoData> {
    let app_data_dir = app_handle
        .path()
        .app_data_dir()
        .map_err(|e| format!("Could not resolve app data directory: {e}"))?;

    let source = Path::new(&source_path);
    save_photo(source, &app_data_dir).map_err(|e| format!("Failed to save photo: {e}"))
}

/// Return the device's current GPS location.  Always returns None on desktop.
#[tauri::command]
pub fn get_location() -> CommandResult<Option<GeoLocation>> {
    Ok(get_current_location())
}

/// Persist a pending observation (species not yet identified) to SQLite.
/// Returns the new observation's row ID.
#[tauri::command]
pub fn save_capture(
    photo: PhotoData,
    location: Option<GeoLocation>,
    season: String,
    state: State<'_, AppState>,
) -> CommandResult<i64> {
    let guard = state
        .conn
        .lock()
        .map_err(|e| format!("State lock poisoned: {e}"))?;

    let conn = guard
        .as_ref()
        .ok_or_else(|| "Database not initialized. Call init_database first.".to_string())?;

    let lat = location.as_ref().map(|l| l.latitude);
    let lon = location.as_ref().map(|l| l.longitude);
    let alt = location.as_ref().and_then(|l| l.altitude);

    insert_pending_observation(
        conn,
        &photo.file_path,
        lat,
        lon,
        alt,
        &photo.timestamp,
        Some(season.as_str()),
    )
    .map_err(|e| format!("Failed to save capture: {e}"))
}
