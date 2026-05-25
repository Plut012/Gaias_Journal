import type { Species } from './species.js';

export type RelationshipType =
	| 'pollination'
	| 'predation'
	| 'symbiosis'
	| 'parasitism'
	| 'habitat'
	| 'food_source';

export interface Relationship {
	id: number;
	species_a_id: number;
	species_b_id: number;
	relationship_type: RelationshipType;
	source: 'observed' | 'reference' | 'inferred';
	created_at: string;
}

export interface EcologyNode {
	species: Species;
	relationships: Relationship[];
}

export interface EcologyGraph {
	nodes: EcologyNode[];
	edges: Relationship[];
}

export interface JournalStats {
	species_count: number;
	observation_count: number;
	relationship_count: number;
}
