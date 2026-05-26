//! Shared data types mirroring the SQLite schema.
//! These structs will be fully used in later phases; allow dead_code for Phase 1 scaffold.

#![allow(dead_code)]

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Species {
    pub id: i64,
    pub common_name: String,
    pub scientific_name: String,
    pub kingdom: Option<String>,
    pub phylum: Option<String>,
    pub class: Option<String>,
    pub order_name: Option<String>,
    pub family: Option<String>,
    pub genus: Option<String>,
    pub conservation: Option<String>,
    pub pixel_art_path: Option<String>,
    pub description: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Observation {
    pub id: i64,
    pub species_id: Option<i64>,
    pub photo_path: String,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub altitude: Option<f64>,
    pub timestamp: String,
    pub season: Option<String>,
    pub notes: Option<String>,
    pub weather: Option<String>,
    pub pending_sync: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Taxonomy {
    pub kingdom: Option<String>,
    pub phylum: Option<String>,
    pub class: Option<String>,
    pub order: Option<String>,
    pub family: Option<String>,
    pub genus: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeciesMatch {
    pub taxon_id: i64,
    pub common_name: String,
    pub scientific_name: String,
    pub confidence: f64,
    pub taxonomy: Taxonomy,
    pub conservation_status: Option<String>,
    pub photo_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentificationResult {
    pub matches: Vec<SpeciesMatch>,
    pub observation_id: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Relationship {
    pub id: i64,
    pub species_a_id: i64,
    pub species_b_id: i64,
    pub relationship_type: String,
    pub source: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncQueueItem {
    pub id: i64,
    pub action: String,
    pub payload: String,
    pub status: String,
    pub retries: i32,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalStats {
    pub species_count: i64,
    pub observation_count: i64,
    pub relationship_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhotoData {
    pub file_path: String,
    pub timestamp: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoLocation {
    pub latitude: f64,
    pub longitude: f64,
    pub altitude: Option<f64>,
    pub accuracy: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaptureResult {
    pub photo: PhotoData,
    pub location: Option<GeoLocation>,
    pub season: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtRequest {
    pub species_id: i64,
    pub common_name: String,
    pub scientific_name: String,
    pub taxonomy_class: Option<String>,
    pub user_photo_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtResult {
    pub species_id: i64,
    pub art_path: String,
    pub generated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtStatus {
    pub state: String, // "ready", "generating", "queued", "failed", "none"
    pub art_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalEntry {
    pub species: Species,
    pub observation_count: i64,
    pub first_seen: String,
    pub last_seen: String,
    pub seasons_observed: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeciesDetail {
    pub species: Species,
    pub observations: Vec<Observation>,
    pub relationships: Vec<RelationshipDisplay>,
    pub seasons_observed: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelationshipDisplay {
    pub related_species: Species,
    pub relationship_type: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetailedJournalStats {
    pub species_count: i64,
    pub observation_count: i64,
    pub kingdom_breakdown: std::collections::HashMap<String, i64>,
    pub conservation_counts: std::collections::HashMap<String, i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EcologyGraphData {
    pub nodes: Vec<EcologyNodeData>,
    pub edges: Vec<EcologyEdgeData>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EcologyNodeData {
    pub species: Species,
    pub observation_count: i64,
    pub connected_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EcologyEdgeData {
    pub from_species_id: i64,
    pub to_species_id: i64,
    pub relationship_type: String,
    pub source: String,
    pub label: String,
}
