//! Database operations for the `species` table.

use crate::db::schema::{Relationship, Species, SpeciesMatch};
use crate::db::DbError;
use rusqlite::Connection;

/// Insert a species from iNaturalist match data, or return the existing record if
/// a species with the same taxon_id (used as primary key) already exists.
pub fn upsert_species(conn: &Connection, match_data: &SpeciesMatch) -> Result<Species, DbError> {
    conn.execute(
        "INSERT OR IGNORE INTO species
            (id, common_name, scientific_name, kingdom, phylum, class, order_name, family, genus, conservation)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        rusqlite::params![
            match_data.taxon_id,
            match_data.common_name,
            match_data.scientific_name,
            match_data.taxonomy.kingdom,
            match_data.taxonomy.phylum,
            match_data.taxonomy.class,
            match_data.taxonomy.order,
            match_data.taxonomy.family,
            match_data.taxonomy.genus,
            match_data.conservation_status,
        ],
    )?;
    get_species(conn, match_data.taxon_id)
}

/// Fetch a species by its primary-key ID (which equals the iNaturalist taxon_id).
pub fn get_species(conn: &Connection, id: i64) -> Result<Species, DbError> {
    let species = conn.query_row(
        "SELECT id, common_name, scientific_name, kingdom, phylum, class, order_name,
                family, genus, conservation, pixel_art_path, description, created_at
         FROM species WHERE id = ?1",
        [id],
        |row| {
            Ok(Species {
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
            })
        },
    )?;
    Ok(species)
}

/// Fetch a species by its iNaturalist taxon_id, returning None if not found.
pub fn get_species_by_taxon_id(conn: &Connection, taxon_id: i64) -> Result<Option<Species>, DbError> {
    match get_species(conn, taxon_id) {
        Ok(s) => Ok(Some(s)),
        Err(DbError::Sqlite(rusqlite::Error::QueryReturnedNoRows)) => Ok(None),
        Err(e) => Err(e),
    }
}

/// Update the pixel_art_path field for a species record after successful generation.
pub fn update_pixel_art_path(conn: &Connection, species_id: i64, art_path: &str) -> Result<(), DbError> {
    conn.execute(
        "UPDATE species SET pixel_art_path = ?1 WHERE id = ?2",
        rusqlite::params![art_path, species_id],
    )?;
    Ok(())
}

/// Fetch all relationships for a species, returning each as a (Relationship, related Species) pair.
/// Returns the OTHER species in the relationship (not the queried species).
pub fn get_relationships_for_species(
    conn: &Connection,
    species_id: i64,
) -> Result<Vec<(Relationship, Species)>, DbError> {
    let mut stmt = conn.prepare(
        "SELECT r.id, r.species_a_id, r.species_b_id, r.relationship_type, r.source, r.created_at,
                s.id, s.common_name, s.scientific_name, s.kingdom, s.phylum, s.class,
                s.order_name, s.family, s.genus, s.conservation, s.pixel_art_path, s.description, s.created_at
         FROM relationship r
         JOIN species s ON (
             CASE WHEN r.species_a_id = ?1 THEN r.species_b_id ELSE r.species_a_id END = s.id
         )
         WHERE r.species_a_id = ?1 OR r.species_b_id = ?1",
    )?;
    let rows = stmt.query_map([species_id], |row| {
        let rel = Relationship {
            id: row.get(0)?,
            species_a_id: row.get(1)?,
            species_b_id: row.get(2)?,
            relationship_type: row.get(3)?,
            source: row.get(4)?,
            created_at: row.get(5)?,
        };
        let related = Species {
            id: row.get(6)?,
            common_name: row.get(7)?,
            scientific_name: row.get(8)?,
            kingdom: row.get(9)?,
            phylum: row.get(10)?,
            class: row.get(11)?,
            order_name: row.get(12)?,
            family: row.get(13)?,
            genus: row.get(14)?,
            conservation: row.get(15)?,
            pixel_art_path: row.get(16)?,
            description: row.get(17)?,
            created_at: row.get(18)?,
        };
        Ok((rel, related))
    })?;
    let mut results = Vec::new();
    for row in rows {
        results.push(row?);
    }
    Ok(results)
}
