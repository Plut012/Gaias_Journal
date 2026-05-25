import type { JournalEntryData } from '$lib/types/index.js';

export type JournalSortBy = 'recent' | 'alphabetical' | 'count' | 'rarity';

/**
 * Svelte 5 rune-based journal state store.
 *
 * Shared singleton — any component that imports this shares the same reactive
 * state without needing a Svelte store subscription.
 */
export const journalState = (() => {
	let entries = $state<JournalEntryData[]>([]);
	let sortBy = $state<JournalSortBy>('recent');
	let filterKingdom = $state<string | null>(null);
	let loading = $state(false);
	let error = $state<string | null>(null);

	function reset() {
		entries = [];
		sortBy = 'recent';
		filterKingdom = null;
		loading = false;
		error = null;
	}

	return {
		get entries() {
			return entries;
		},
		set entries(v: JournalEntryData[]) {
			entries = v;
		},
		get sortBy() {
			return sortBy;
		},
		set sortBy(v: JournalSortBy) {
			sortBy = v;
		},
		get filterKingdom() {
			return filterKingdom;
		},
		set filterKingdom(v: string | null) {
			filterKingdom = v;
		},
		get loading() {
			return loading;
		},
		set loading(v: boolean) {
			loading = v;
		},
		get error() {
			return error;
		},
		set error(v: string | null) {
			error = v;
		},
		reset
	};
})();
