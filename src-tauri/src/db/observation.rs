//! Database operations for the `observation` table.

use crate::db::schema::Observation;
use crate::db::DbError;
use rusqlite::Connection;

/// Insert a pending observation (no species identified yet) and return its row ID.
pub fn insert_pending_observation(
    conn: &Connection,
    photo_path: &str,
    lat: Option<f64>,
    lon: Option<f64>,
    alt: Option<f64>,
    timestamp: &str,
    season: Option<&str>,
) -> Result<i64, DbError> {
    conn.execute(
        "INSERT INTO observation (photo_path, latitude, longitude, altitude, timestamp, season, pending_sync)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, TRUE)",
        rusqlite::params![photo_path, lat, lon, alt, timestamp, season],
    )?;
    Ok(conn.last_insert_rowid())
}

/// Fetch a single observation by its primary-key ID.
pub fn get_observation(conn: &Connection, id: i64) -> Result<Observation, DbError> {
    let obs = conn.query_row(
        "SELECT id, species_id, photo_path, latitude, longitude, altitude,
                timestamp, season, notes, weather, pending_sync
         FROM observation WHERE id = ?1",
        [id],
        |row| {
            Ok(Observation {
                id: row.get(0)?,
                species_id: row.get::<_, Option<i64>>(1)?,
                photo_path: row.get(2)?,
                latitude: row.get(3)?,
                longitude: row.get(4)?,
                altitude: row.get(5)?,
                timestamp: row.get(6)?,
                season: row.get(7)?,
                notes: row.get(8)?,
                weather: row.get(9)?,
                pending_sync: row.get::<_, bool>(10).unwrap_or(false),
            })
        },
    )?;
    Ok(obs)
}

/// Update the species_id on an observation after identification is confirmed.
pub fn link_species(conn: &Connection, observation_id: i64, species_id: i64) -> Result<(), DbError> {
    conn.execute(
        "UPDATE observation SET species_id = ?1 WHERE id = ?2",
        rusqlite::params![species_id, observation_id],
    )?;
    Ok(())
}
