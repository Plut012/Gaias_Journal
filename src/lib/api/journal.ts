import { invoke } from '@tauri-apps/api/core';
import type { DetailedJournalStats, JournalEntryData, SpeciesDetailData } from '$lib/types/index.js';

/**
 * Fetch all discovered species with observation aggregates.
 * @param sortBy - "recent" | "alphabetical" | "count" | "rarity"
 * @param filterKingdom - Optional kingdom filter ("Animalia", "Plantae", etc.)
 */
export async function getJournal(
	sortBy?: string,
	filterKingdom?: string
): Promise<JournalEntryData[]> {
	return invoke<JournalEntryData[]>('get_journal', {
		sortBy: sortBy ?? null,
		filterKingdom: filterKingdom ?? null
	});
}

/**
 * Fetch full detail for a single species by ID, including all observations and relationships.
 */
export async function getSpeciesDetail(speciesId: number): Promise<SpeciesDetailData> {
	return invoke<SpeciesDetailData>('get_species_detail', { speciesId });
}

/**
 * Fetch detailed journal statistics including kingdom and conservation breakdowns.
 */
export async function getJournalStats(): Promise<DetailedJournalStats> {
	return invoke<DetailedJournalStats>('get_journal_stats');
}

/**
 * Save or update notes on an observation.
 */
export async function addObservationNotes(
	observationId: number,
	notes: string
): Promise<void> {
	return invoke<void>('add_observation_notes', { observationId, notes });
}
