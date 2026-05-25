//! Tauri commands for the journal UI — browsing and querying discovered species.

use crate::db::observation::{get_observations_for_species, update_notes};
use crate::db::schema::{DetailedJournalStats, JournalEntry, RelationshipDisplay, SpeciesDetail};
use crate::db::species::get_relationships_for_species;
use crate::AppState;
use rusqlite::params;
use std::collections::HashMap;
use tauri::State;

type CommandResult<T> = Result<T, String>;

/// Return all species that have at least one observation, with aggregate data.
///
/// `sort_by`: "recent" (default), "alphabetical", "count", "rarity"
/// `filter_kingdom`: optional kingdom filter ("Animalia", "Plantae", etc.)
#[tauri::command]
pub fn get_journal(
    sort_by: Option<String>,
    filter_kingdom: Option<String>,
    state: State<'_, AppState>,
) -> CommandResult<Vec<JournalEntry>> {
    let guard = state
        .conn
        .lock()
        .map_err(|e| format!("State lock poisoned: {e}"))?;
    let conn = guard
        .as_ref()
        .ok_or_else(|| "Database not initialized. Call init_database first.".to_string())?;

    let sort_clause = match sort_by.as_deref() {
        Some("alphabetical") => "ORDER BY s.common_name ASC",
        Some("count") => "ORDER BY observation_count DESC",
        Some("rarity") => {
            "ORDER BY CASE s.conservation \
             WHEN 'CR' THEN 1 WHEN 'EN' THEN 2 WHEN 'VU' THEN 3 \
             WHEN 'NT' THEN 4 WHEN 'LC' THEN 5 ELSE 6 END ASC"
        }
        _ => "ORDER BY last_seen DESC", // "recent" is the default
    };

    let base_sql = format!(
        "SELECT s.id, s.common_name, s.scientific_name, s.kingdom, s.phylum, s.class,
                s.order_name, s.family, s.genus, s.conservation, s.pixel_art_path,
                s.description, s.created_at,
                COUNT(o.id) as observation_count,
                MIN(o.timestamp) as first_seen,
                MAX(o.timestamp) as last_seen,
                GROUP_CONCAT(DISTINCT o.season) as seasons
         FROM species s
         JOIN observation o ON s.id = o.species_id
         WHERE o.species_id IS NOT NULL{kingdom_filter}
         GROUP BY s.id
         {sort_clause}",
        kingdom_filter = if filter_kingdom.is_some() {
            " AND s.kingdom = ?1"
        } else {
            ""
        },
        sort_clause = sort_clause,
    );

    let mut entries: Vec<JournalEntry> = Vec::new();

    if let Some(kingdom) = &filter_kingdom {
        let mut stmt = conn
            .prepare(&base_sql)
            .map_err(|e| format!("Failed to prepare journal query: {e}"))?;
        let rows = stmt
            .query_map(params![kingdom], |row| {
                Ok(map_journal_row(row))
            })
            .map_err(|e| format!("Journal query failed: {e}"))?;
        for row in rows {
            entries.push(row.map_err(|e| format!("Row mapping failed: {e}"))?);
        }
    } else {
        let mut stmt = conn
            .prepare(&base_sql)
            .map_err(|e| format!("Failed to prepare journal query: {e}"))?;
        let rows = stmt
            .query_map([], |row| Ok(map_journal_row(row)))
            .map_err(|e| format!("Journal query failed: {e}"))?;
        for row in rows {
            entries.push(row.map_err(|e| format!("Row mapping failed: {e}"))?);
        }
    }

    Ok(entries)
}

fn map_journal_row(row: &rusqlite::Row<'_>) -> JournalEntry {
    use crate::db::schema::Species;
    let seasons_raw: Option<String> = row.get(16).unwrap_or(None);
    let seasons_observed: Vec<String> = seasons_raw
        .unwrap_or_default()
        .split(',')
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect();

    JournalEntry {
        species: Species {
            id: row.get(0).unwrap_or(0),
            common_name: row.get(1).unwrap_or_default(),
            scientific_name: row.get(2).unwrap_or_default(),
            kingdom: row.get(3).unwrap_or(None),
            phylum: row.get(4).unwrap_or(None),
            class: row.get(5).unwrap_or(None),
            order_name: row.get(6).unwrap_or(None),
            family: row.get(7).unwrap_or(None),
            genus: row.get(8).unwrap_or(None),
            conservation: row.get(9).unwrap_or(None),
            pixel_art_path: row.get(10).unwrap_or(None),
            description: row.get(11).unwrap_or(None),
            created_at: row.get(12).unwrap_or_default(),
        },
        observation_count: row.get(13).unwrap_or(0),
        first_seen: row.get(14).unwrap_or_default(),
        last_seen: row.get(15).unwrap_or_default(),
        seasons_observed,
    }
}

/// Return full detail for a single species: species record, all observations, relationships, seasons.
#[tauri::command]
pub fn get_species_detail(
    species_id: i64,
    state: State<'_, AppState>,
) -> CommandResult<SpeciesDetail> {
    let guard = state
        .conn
        .lock()
        .map_err(|e| format!("State lock poisoned: {e}"))?;
    let conn = guard
        .as_ref()
        .ok_or_else(|| "Database not initialized. Call init_database first.".to_string())?;

    let species = crate::db::species::get_species(conn, species_id)
        .map_err(|e| format!("Species not found: {e}"))?;

    let observations = get_observations_for_species(conn, species_id)
        .map_err(|e| format!("Failed to fetch observations: {e}"))?;

    let seasons_observed: Vec<String> = {
        let mut seen = std::collections::HashSet::new();
        observations
            .iter()
            .filter_map(|o| o.season.clone())
            .filter(|s| seen.insert(s.clone()))
            .collect()
    };

    let rel_pairs = get_relationships_for_species(conn, species_id)
        .map_err(|e| format!("Failed to fetch relationships: {e}"))?;

    let relationships: Vec<RelationshipDisplay> = rel_pairs
        .into_iter()
        .map(|(rel, related)| RelationshipDisplay {
            related_species: related,
            relationship_type: rel.relationship_type,
            source: rel.source,
        })
        .collect();

    Ok(SpeciesDetail {
        species,
        observations,
        relationships,
        seasons_observed,
    })
}

/// Return journal statistics including kingdom and conservation breakdowns.
#[tauri::command]
pub fn get_journal_stats(state: State<'_, AppState>) -> CommandResult<DetailedJournalStats> {
    let guard = state
        .conn
        .lock()
        .map_err(|e| format!("State lock poisoned: {e}"))?;
    let conn = guard
        .as_ref()
        .ok_or_else(|| "Database not initialized. Call init_database first.".to_string())?;

    // Count distinct species with at least one observation.
    let species_count: i64 = conn
        .query_row(
            "SELECT COUNT(DISTINCT s.id) FROM species s
             JOIN observation o ON s.id = o.species_id",
            [],
            |row| row.get(0),
        )
        .map_err(|e| format!("Failed to count species: {e}"))?;

    let observation_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM observation", [], |row| row.get(0))
        .map_err(|e| format!("Failed to count observations: {e}"))?;

    // Kingdom breakdown.
    let mut kingdom_breakdown: HashMap<String, i64> = HashMap::new();
    {
        let mut stmt = conn
            .prepare(
                "SELECT COALESCE(s.kingdom, 'Unknown'), COUNT(DISTINCT s.id)
                 FROM species s
                 JOIN observation o ON s.id = o.species_id
                 GROUP BY s.kingdom",
            )
            .map_err(|e| format!("Failed to prepare kingdom query: {e}"))?;
        let rows = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
            })
            .map_err(|e| format!("Kingdom query failed: {e}"))?;
        for row in rows {
            let (kingdom, count) = row.map_err(|e| format!("Kingdom row error: {e}"))?;
            kingdom_breakdown.insert(kingdom, count);
        }
    }

    // Conservation counts.
    let mut conservation_counts: HashMap<String, i64> = HashMap::new();
    {
        let mut stmt = conn
            .prepare(
                "SELECT COALESCE(s.conservation, 'Unknown'), COUNT(DISTINCT s.id)
                 FROM species s
                 JOIN observation o ON s.id = o.species_id
                 GROUP BY s.conservation",
            )
            .map_err(|e| format!("Failed to prepare conservation query: {e}"))?;
        let rows = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
            })
            .map_err(|e| format!("Conservation query failed: {e}"))?;
        for row in rows {
            let (status, count) = row.map_err(|e| format!("Conservation row error: {e}"))?;
            conservation_counts.insert(status, count);
        }
    }

    Ok(DetailedJournalStats {
        species_count,
        observation_count,
        kingdom_breakdown,
        conservation_counts,
    })
}

/// Update the notes field on an observation.
#[tauri::command]
pub fn add_observation_notes(
    observation_id: i64,
    notes: String,
    state: State<'_, AppState>,
) -> CommandResult<()> {
    let guard = state
        .conn
        .lock()
        .map_err(|e| format!("State lock poisoned: {e}"))?;
    let conn = guard
        .as_ref()
        .ok_or_else(|| "Database not initialized. Call init_database first.".to_string())?;

    update_notes(conn, observation_id, &notes)
        .map_err(|e| format!("Failed to update notes: {e}"))
}
