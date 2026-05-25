export type ConservationStatus = 'LC' | 'NT' | 'VU' | 'EN' | 'CR' | 'EW' | 'EX';

export interface JournalEntryData {
	species: Species;
	observation_count: number;
	first_seen: string;
	last_seen: string;
	seasons_observed: string[];
}

export interface RelationshipDisplay {
	related_species: Species;
	relationship_type: string;
	source: string;
}

export interface SpeciesDetailData {
	species: Species;
	observations: import('./observation.js').Observation[];
	relationships: RelationshipDisplay[];
	seasons_observed: string[];
}

export interface DetailedJournalStats {
	species_count: number;
	observation_count: number;
	kingdom_breakdown: Record<string, number>;
	conservation_counts: Record<string, number>;
}

export interface Species {
	id: number;
	common_name: string;
	scientific_name: string;
	kingdom?: string;
	phylum?: string;
	class?: string;
	order_name?: string;
	family?: string;
	genus?: string;
	conservation?: string;
	pixel_art_path?: string;
	description?: string;
	created_at: string;
}

export interface Taxonomy {
	kingdom?: string;
	phylum?: string;
	class?: string;
	order?: string;
	family?: string;
	genus?: string;
}

export interface SpeciesMatch {
	taxon_id: number;
	common_name: string;
	scientific_name: string;
	confidence: number;
	taxonomy: Taxonomy;
	conservation_status?: string;
	photo_url?: string;
}

export interface IdentificationResult {
	matches: SpeciesMatch[];
	observation_id: number;
}

export interface ArtRequest {
	species_id: number;
	common_name: string;
	scientific_name: string;
	taxonomy_class?: string;
	user_photo_path: string;
}

export interface ArtResult {
	species_id: number;
	art_path: string;
	generated_at: string;
}

export interface ArtStatus {
	state: 'ready' | 'generating' | 'queued' | 'failed' | 'none';
	art_path?: string;
}
