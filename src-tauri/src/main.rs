// Prevent a console window from appearing on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod db;

use rusqlite::Connection;
use std::sync::Mutex;

/// Shared application state: a single SQLite connection protected by a mutex.
/// Using `Option` so the connection can be initialised lazily via `init_database`.
pub struct AppState {
    pub conn: Mutex<Option<Connection>>,
}

fn main() {
    tauri::Builder::default()
        .manage(AppState {
            conn: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            commands::init_database,
            commands::get_stats,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Gaia's Journal");
}
