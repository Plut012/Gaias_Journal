//! Tauri commands for the ecology web feature.

use crate::db::relationship::{
    get_all_relationships, get_all_species_with_observations, insert_relationship,
    relationship_exists,
};
use crate::db::schema::{EcologyEdgeData, EcologyGraphData, EcologyNodeData, Relationship};
use crate::db::species::get_species;
use crate::services::ecology::{find_matching_relationships, load_common_relationships};
use crate::AppState;
use std::collections::HashMap;
use tauri::State;

type CommandResult<T> = Result<T, String>;

/// Convert a relationship_type string to a human-readable label.
fn relationship_label(rel_type: &str) -> &'static str {
    match rel_type {
        "pollination" => "pollinates",
        "predation" => "preys on",
        "symbiosis" => "symbiotic with",
        "parasitism" => "parasitizes",
        "habitat" => "inhabits",
        "food_source" => "feeds on",
        _ => "related to",
    }
}

/// Return the full ecology graph: all species-with-observations as nodes plus
/// all stored relationships as edges.
#[tauri::command]
pub fn get_ecology_web(state: State<'_, AppState>) -> CommandResult<EcologyGraphData> {
    let guard = state
        .conn
        .lock()
        .map_err(|e| format!("State lock poisoned: {e}"))?;
    let conn = guard
        .as_ref()
        .ok_or_else(|| "Database not initialized. Call init_database first.".to_string())?;

    let species_with_counts = get_all_species_with_observations(conn)
        .map_err(|e| format!("Failed to fetch species: {e}"))?;

    let relationships = get_all_relationships(conn)
        .map_err(|e| format!("Failed to fetch relationships: {e}"))?;

    // Count connections per species for node sizing.
    let mut connection_counts: HashMap<i64, i64> = HashMap::new();
    for rel in &relationships {
        *connection_counts.entry(rel.species_a_id).or_insert(0) += 1;
        *connection_counts.entry(rel.species_b_id).or_insert(0) += 1;
    }

    let nodes: Vec<EcologyNodeData> = species_with_counts
        .into_iter()
        .map(|(species, obs_count)| {
            let connected_count = *connection_counts.get(&species.id).unwrap_or(&0);
            EcologyNodeData {
                species,
                observation_count: obs_count,
                connected_count,
            }
        })
        .collect();

    let edges: Vec<EcologyEdgeData> = relationships
        .into_iter()
        .map(|rel| {
            let label = relationship_label(&rel.relationship_type).to_string();
            EcologyEdgeData {
                from_species_id: rel.species_a_id,
                to_species_id: rel.species_b_id,
                relationship_type: rel.relationship_type,
                source: rel.source,
                label,
            }
        })
        .collect();

    Ok(EcologyGraphData { nodes, edges })
}

/// Return all relationship edges for a single species.
#[tauri::command]
pub fn get_species_relationships(
    species_id: i64,
    state: State<'_, AppState>,
) -> CommandResult<Vec<EcologyEdgeData>> {
    let guard = state
        .conn
        .lock()
        .map_err(|e| format!("State lock poisoned: {e}"))?;
    let conn = guard
        .as_ref()
        .ok_or_else(|| "Database not initialized. Call init_database first.".to_string())?;

    let pairs = crate::db::species::get_relationships_for_species(conn, species_id)
        .map_err(|e| format!("Failed to fetch relationships: {e}"))?;

    let edges = pairs
        .into_iter()
        .map(|(rel, _related)| {
            let label = relationship_label(&rel.relationship_type).to_string();
            EcologyEdgeData {
                from_species_id: rel.species_a_id,
                to_species_id: rel.species_b_id,
                relationship_type: rel.relationship_type,
                source: rel.source,
                label,
            }
        })
        .collect();

    Ok(edges)
}

/// Check the common relationships dataset for matches between the given species
/// and any other species already in the journal, insert new ones, and return
/// the newly added edges.
#[tauri::command]
pub fn lookup_relationships(
    species_id: i64,
    state: State<'_, AppState>,
) -> CommandResult<Vec<EcologyEdgeData>> {
    let guard = state
        .conn
        .lock()
        .map_err(|e| format!("State lock poisoned: {e}"))?;
    let conn = guard
        .as_ref()
        .ok_or_else(|| "Database not initialized. Call init_database first.".to_string())?;

    let species = get_species(conn, species_id)
        .map_err(|e| format!("Species not found: {e}"))?;

    let all_with_obs = get_all_species_with_observations(conn)
        .map_err(|e| format!("Failed to fetch species: {e}"))?;
    let existing: Vec<_> = all_with_obs.into_iter().map(|(s, _)| s).collect();

    let common_rels = load_common_relationships();
    let matches = find_matching_relationships(&species, &existing, &common_rels);

    let mut added = Vec::new();
    for (a_id, b_id, rel_type, label) in matches {
        let exists = relationship_exists(conn, a_id, b_id, &rel_type)
            .unwrap_or(true); // on error, skip to be safe
        if !exists {
            if let Ok(_) = insert_relationship(conn, a_id, b_id, &rel_type, "reference") {
                added.push(EcologyEdgeData {
                    from_species_id: a_id,
                    to_species_id: b_id,
                    relationship_type: rel_type,
                    source: "reference".to_string(),
                    label,
                });
            }
        }
    }

    Ok(added)
}

/// Manually record an observed relationship between two species.
#[tauri::command]
pub fn add_observed_relationship(
    species_a_id: i64,
    species_b_id: i64,
    relationship_type: String,
    state: State<'_, AppState>,
) -> CommandResult<Relationship> {
    let guard = state
        .conn
        .lock()
        .map_err(|e| format!("State lock poisoned: {e}"))?;
    let conn = guard
        .as_ref()
        .ok_or_else(|| "Database not initialized. Call init_database first.".to_string())?;

    let exists = relationship_exists(conn, species_a_id, species_b_id, &relationship_type)
        .map_err(|e| format!("Failed to check for duplicate: {e}"))?;

    if exists {
        return Err(format!(
            "A '{relationship_type}' relationship between these species already exists."
        ));
    }

    let rel = insert_relationship(conn, species_a_id, species_b_id, &relationship_type, "observed")
        .map_err(|e| format!("Failed to insert relationship: {e}"))?;

    Ok(rel)
}
