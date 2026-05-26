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

// Legacy graph types (kept for compatibility)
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

// Types matching the Rust EcologyGraphData returned by get_ecology_web command
export interface EcologyNodeData {
	species: Species;
	observation_count: number;
	connected_count: number;
}

export interface EcologyEdgeData {
	from_species_id: number;
	to_species_id: number;
	relationship_type: string;
	source: string;
	label: string;
}

export interface EcologyGraphData {
	nodes: EcologyNodeData[];
	edges: EcologyEdgeData[];
}
