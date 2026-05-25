import { invoke } from '@tauri-apps/api/core';
import type { IdentificationResult, Species, SpeciesMatch } from '$lib/types/index.js';

/**
 * Send a captured observation's photo to the iNaturalist CV API and return
 * the top species matches with confidence scores.
 */
export async function identifySpecies(observationId: number): Promise<IdentificationResult> {
	return invoke<IdentificationResult>('identify_species', { observationId });
}

/**
 * Confirm an identification: upserts the species record in the local database
 * and links it to the observation. Returns the stored species record.
 */
export async function confirmIdentification(
	observationId: number,
	speciesMatch: SpeciesMatch
): Promise<Species> {
	return invoke<Species>('confirm_identification', { observationId, speciesMatch });
}

/**
 * Queue an identification for later processing when the device is offline.
 * Adds an entry to the sync_queue table.
 */
export async function queueIdentification(observationId: number): Promise<void> {
	return invoke<void>('queue_identification', { observationId });
}
