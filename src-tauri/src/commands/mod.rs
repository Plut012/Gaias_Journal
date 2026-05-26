pub mod art;
pub mod capture;
pub mod ecology;
pub mod identify;
pub mod journal;

use crate::db::{count_rows, open_and_migrate};
use crate::db::schema::JournalStats;
use crate::AppState;
use tauri::{AppHandle, Manager, State};

type CommandResult<T> = Result<T, String>;

/// Initialize the SQLite database in the app data directory and run pending migrations.
/// Safe to call multiple times — migrations are idempotent.
#[tauri::command]
pub fn init_database(app_handle: AppHandle, state: State<'_, AppState>) -> CommandResult<String> {
    let app_data_dir = app_handle
        .path()
        .app_data_dir()
        .map_err(|e| format!("Could not resolve app data directory: {e}"))?;

    std::fs::create_dir_all(&app_data_dir)
        .map_err(|e| format!("Could not create app data directory: {e}"))?;

    let db_path = app_data_dir.join("gaias_journal.db");

    let conn = open_and_migrate(&db_path)
        .map_err(|e| format!("Database initialization failed: {e}"))?;

    let mut guard = state
        .conn
        .lock()
        .map_err(|e| format!("State lock poisoned: {e}"))?;
    *guard = Some(conn);

    Ok(format!(
        "Database initialized at {}",
        db_path.display()
    ))
}

/// Return row counts from the three primary tables.
#[tauri::command]
pub fn get_stats(state: State<'_, AppState>) -> CommandResult<JournalStats> {
    let guard = state
        .conn
        .lock()
        .map_err(|e| format!("State lock poisoned: {e}"))?;

    let conn = guard
        .as_ref()
        .ok_or_else(|| "Database not initialized. Call init_database first.".to_string())?;

    let species_count =
        count_rows(conn, "species").map_err(|e| format!("Failed to count species: {e}"))?;
    let observation_count =
        count_rows(conn, "observation").map_err(|e| format!("Failed to count observations: {e}"))?;
    let relationship_count =
        count_rows(conn, "relationship").map_err(|e| format!("Failed to count relationships: {e}"))?;

    Ok(JournalStats {
        species_count,
        observation_count,
        relationship_count,
    })
}
