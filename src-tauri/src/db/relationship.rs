//! Database operations for the `relationship` table.

use crate::db::schema::{Relationship, Species};
use crate::db::DbError;
use rusqlite::Connection;

/// Insert a new ecological relationship between two species.
/// Returns the newly created record.
/// Caller should check `relationship_exists` first to avoid duplicates.
pub fn insert_relationship(
    conn: &Connection,
    species_a_id: i64,
    species_b_id: i64,
    relationship_type: &str,
    source: &str,
) -> Result<Relationship, DbError> {
    conn.execute(
        "INSERT INTO relationship (species_a_id, species_b_id, relationship_type, source)
         VALUES (?1, ?2, ?3, ?4)",
        rusqlite::params![species_a_id, species_b_id, relationship_type, source],
    )?;
    let id = conn.last_insert_rowid();
    let rel = conn.query_row(
        "SELECT id, species_a_id, species_b_id, relationship_type, source, created_at
         FROM relationship WHERE id = ?1",
        [id],
        |row| {
            Ok(Relationship {
                id: row.get(0)?,
                species_a_id: row.get(1)?,
                species_b_id: row.get(2)?,
                relationship_type: row.get(3)?,
                source: row.get(4)?,
                created_at: row.get(5)?,
            })
        },
    )?;
    Ok(rel)
}

/// Check whether a relationship of the given type already exists between two species.
/// Checks both orderings: (a,b) and (b,a) are treated as the same relationship.
pub fn relationship_exists(
    conn: &Connection,
    species_a_id: i64,
    species_b_id: i64,
    relationship_type: &str,
) -> Result<bool, DbError> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM relationship
         WHERE relationship_type = ?3
           AND ((species_a_id = ?1 AND species_b_id = ?2)
             OR (species_a_id = ?2 AND species_b_id = ?1))",
        rusqlite::params![species_a_id, species_b_id, relationship_type],
        |row| row.get(0),
    )?;
    Ok(count > 0)
}

/// Fetch all relationships stored in the journal.
pub fn get_all_relationships(conn: &Connection) -> Result<Vec<Relationship>, DbError> {
    let mut stmt = conn.prepare(
        "SELECT id, species_a_id, species_b_id, relationship_type, source, created_at
         FROM relationship",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(Relationship {
            id: row.get(0)?,
            species_a_id: row.get(1)?,
            species_b_id: row.get(2)?,
            relationship_type: row.get(3)?,
            source: row.get(4)?,
            created_at: row.get(5)?,
        })
    })?;
    let mut results = Vec::new();
    for row in rows {
        results.push(row?);
    }
    Ok(results)
}

/// Fetch all species that have at least one observation, along with their observation count.
pub fn get_all_species_with_observations(
    conn: &Connection,
) -> Result<Vec<(Species, i64)>, DbError> {
    let mut stmt = conn.prepare(
        "SELECT s.id, s.common_name, s.scientific_name, s.kingdom, s.phylum, s.class,
                s.order_name, s.family, s.genus, s.conservation, s.pixel_art_path,
                s.description, s.created_at, COUNT(o.id) as obs_count
         FROM species s
         JOIN observation o ON s.id = o.species_id
         GROUP BY s.id",
    )?;
    let rows = stmt.query_map([], |row| {
        let species = Species {
            id: row.get(0)?,
            common_name: row.get(1)?,
            scientific_name: row.get(2)?,
            kingdom: row.get(3)?,
            phylum: row.get(4)?,
            class: row.get(5)?,
            order_name: row.get(6)?,
            family: row.get(7)?,
            genus: row.get(8)?,
            conservation: row.get(9)?,
            pixel_art_path: row.get(10)?,
            description: row.get(11)?,
            created_at: row.get(12)?,
        };
        let obs_count: i64 = row.get(13)?;
        Ok((species, obs_count))
    })?;
    let mut results = Vec::new();
    for row in rows {
        results.push(row?);
    }
    Ok(results)
}
