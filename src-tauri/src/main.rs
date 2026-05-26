// Prevent a console window from appearing on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod db;
mod services;

use rusqlite::Connection;
use std::sync::Mutex;

/// Shared application state: a single SQLite connection protected by a mutex.
/// Using `Option` so the connection can be initialised lazily via `init_database`.
pub struct AppState {
    pub conn: Mutex<Option<Connection>>,
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState {
            conn: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            commands::init_database,
            commands::get_stats,
            commands::capture::save_photo_from_path,
            commands::capture::get_location,
            commands::capture::save_capture,
            commands::identify::identify_species,
            commands::identify::confirm_identification,
            commands::identify::queue_identification,
            commands::art::generate_pixel_art,
            commands::art::get_art_status,
            commands::journal::get_journal,
            commands::journal::get_species_detail,
            commands::journal::get_journal_stats,
            commands::journal::add_observation_notes,
            commands::ecology::get_ecology_web,
            commands::ecology::get_species_relationships,
            commands::ecology::lookup_relationships,
            commands::ecology::add_observed_relationship,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Gaia's Journal");
}
