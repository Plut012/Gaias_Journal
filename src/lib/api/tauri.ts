import { invoke } from '@tauri-apps/api/core';
import type { JournalStats } from '$lib/types/index.js';

/**
 * Initialize the SQLite database in the app data directory.
 * Safe to call on every startup — migrations are idempotent.
 * Returns a status message string on success.
 */
export async function initDatabase(): Promise<string> {
	return invoke<string>('init_database');
}

/**
 * Fetch row counts from the three primary tables.
 * Requires initDatabase() to have been called first.
 */
export async function getStats(): Promise<JournalStats> {
	return invoke<JournalStats>('get_stats');
}
