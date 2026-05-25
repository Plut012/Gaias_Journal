export type ConservationStatus = 'LC' | 'NT' | 'VU' | 'EN' | 'CR' | 'EW' | 'EX';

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
