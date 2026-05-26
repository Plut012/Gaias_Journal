import type { EcologyGraphData } from '$lib/types/index.js';

/**
 * Svelte 5 rune-based ecology state store.
 *
 * Shared singleton — any component that imports this shares the same reactive
 * state without needing a Svelte store subscription.
 */
export const ecologyState = (() => {
	let graph = $state<EcologyGraphData | null>(null);
	let focusedNodeId = $state<number | null>(null);
	let loading = $state(false);
	let error = $state<string | null>(null);

	function reset() {
		graph = null;
		focusedNodeId = null;
		loading = false;
		error = null;
	}

	return {
		get graph() {
			return graph;
		},
		set graph(v: EcologyGraphData | null) {
			graph = v;
		},
		get focusedNodeId() {
			return focusedNodeId;
		},
		set focusedNodeId(v: number | null) {
			focusedNodeId = v;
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
