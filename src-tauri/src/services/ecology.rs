//! Ecological relationship inference service.
//!
//! Matches new species against a curated dataset of common relationships to
//! automatically populate the ecology web when a species is confirmed.

use crate::db::schema::Species;
use serde::Deserialize;

/// A common ecological relationship defined by taxonomic family and/or genus.
#[derive(Debug, Clone, Deserialize)]
pub struct CommonRelationship {
    pub family_a: Option<String>,
    pub genus_a: Option<String>,
    pub family_b: Option<String>,
    pub genus_b: Option<String>,
    pub relationship_type: String,
    pub label: String,
}

/// Load the curated list of common relationships from the embedded JSON dataset.
/// The JSON file is embedded at compile time so no runtime I/O is needed.
pub fn load_common_relationships() -> Vec<CommonRelationship> {
    let data = include_str!("../../data/common_relationships.json");
    serde_json::from_str(data).unwrap_or_default()
}

/// Test whether a species matches a taxonomic descriptor (family or genus level).
fn matches(species: &Species, family: Option<&str>, genus: Option<&str>) -> bool {
    // A genus match is more specific and sufficient.
    if let Some(g) = genus {
        if let Some(sg) = &species.genus {
            if sg.eq_ignore_ascii_case(g) {
                return true;
            }
        }
    }
    // A family match is broader but still valid.
    if let Some(f) = family {
        if let Some(sf) = &species.family {
            if sf.eq_ignore_ascii_case(f) {
                return true;
            }
        }
    }
    false
}

/// Find all matching ecological relationships between a newly confirmed species
/// and the species already in the journal.
///
/// Returns tuples of `(species_a_id, species_b_id, relationship_type, label)`.
/// The new species may appear on either side of the relationship.
pub fn find_matching_relationships(
    new_species: &Species,
    existing_species: &[Species],
    common_rels: &[CommonRelationship],
) -> Vec<(i64, i64, String, String)> {
    let mut results = Vec::new();

    for rel in common_rels {
        let new_is_a = matches(
            new_species,
            rel.family_a.as_deref(),
            rel.genus_a.as_deref(),
        );
        let new_is_b = matches(
            new_species,
            rel.family_b.as_deref(),
            rel.genus_b.as_deref(),
        );

        if !new_is_a && !new_is_b {
            continue;
        }

        for existing in existing_species {
            // Don't create a self-relationship.
            if existing.id == new_species.id {
                continue;
            }

            if new_is_a {
                // new_species is side A — existing must match side B
                if matches(
                    existing,
                    rel.family_b.as_deref(),
                    rel.genus_b.as_deref(),
                ) {
                    results.push((
                        new_species.id,
                        existing.id,
                        rel.relationship_type.clone(),
                        rel.label.clone(),
                    ));
                }
            }

            if new_is_b {
                // new_species is side B — existing must match side A
                if matches(
                    existing,
                    rel.family_a.as_deref(),
                    rel.genus_a.as_deref(),
                ) {
                    results.push((
                        existing.id,
                        new_species.id,
                        rel.relationship_type.clone(),
                        rel.label.clone(),
                    ));
                }
            }
        }
    }

    results
}
