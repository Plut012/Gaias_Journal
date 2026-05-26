import { invoke } from '@tauri-apps/api/core';
import type { EcologyEdgeData, EcologyGraphData, Relationship } from '$lib/types/index.js';

/**
 * Fetch the full ecology graph: all species-with-observations as nodes and
 * all stored relationships as edges.
 */
export async function getEcologyWeb(): Promise<EcologyGraphData> {
	return invoke<EcologyGraphData>('get_ecology_web');
}

/**
 * Fetch all relationship edges for a single species.
 */
export async function getSpeciesRelationships(speciesId: number): Promise<EcologyEdgeData[]> {
	return invoke<EcologyEdgeData[]>('get_species_relationships', { speciesId });
}

/**
 * Check the common relationships dataset for the given species, insert any new
 * relationships found, and return the newly added edges.
 */
export async function lookupRelationships(speciesId: number): Promise<EcologyEdgeData[]> {
	return invoke<EcologyEdgeData[]>('lookup_relationships', { speciesId });
}

/**
 * Manually record an observed relationship between two species.
 */
export async function addObservedRelationship(
	speciesAId: number,
	speciesBId: number,
	relationshipType: string
): Promise<Relationship> {
	return invoke<Relationship>('add_observed_relationship', {
		speciesAId,
		speciesBId,
		relationshipType
	});
}
