import type { IdentificationResult, SpeciesMatch } from '$lib/types/index.js';

export type IdentifyStatus = 'idle' | 'identifying' | 'results' | 'confirming' | 'error';

/**
 * Svelte 5 rune-based identification state.
 *
 * Shared singleton — any component that imports this object shares the same
 * reactive state without needing a Svelte store subscription.
 */
export const identifyState = (() => {
	let status = $state<IdentifyStatus>('idle');
	let result = $state<IdentificationResult | null>(null);
	let selectedMatch = $state<SpeciesMatch | null>(null);
	let error = $state<string | null>(null);

	function reset() {
		status = 'idle';
		result = null;
		selectedMatch = null;
		error = null;
	}

	return {
		get status() {
			return status;
		},
		set status(v: IdentifyStatus) {
			status = v;
		},
		get result() {
			return result;
		},
		set result(v: IdentificationResult | null) {
			result = v;
		},
		get selectedMatch() {
			return selectedMatch;
		},
		set selectedMatch(v: SpeciesMatch | null) {
			selectedMatch = v;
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
