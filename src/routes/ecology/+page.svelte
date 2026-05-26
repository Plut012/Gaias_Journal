<script lang="ts">
	import { onMount } from 'svelte';
	import { getEcologyWeb, addObservedRelationship } from '$lib/api/ecology.js';
	import { getJournal } from '$lib/api/journal.js';
	import EcologyWeb from '$lib/components/EcologyWeb.svelte';
	import EcologyLegend from '$lib/components/EcologyLegend.svelte';
	import { ecologyState } from '$lib/stores/ecology.js';
	import type { JournalEntryData } from '$lib/types/index.js';

	const RELATIONSHIP_TYPES = [
		{ value: 'pollination', label: 'Pollination' },
		{ value: 'predation', label: 'Predation' },
		{ value: 'symbiosis', label: 'Symbiosis' },
		{ value: 'parasitism', label: 'Parasitism' },
		{ value: 'habitat', label: 'Habitat' },
		{ value: 'food_source', label: 'Food Source' }
	];

	let journalEntries = $state<JournalEntryData[]>([]);
	let showAddModal = $state(false);
	let addSpeciesA = $state<number | null>(null);
	let addSpeciesB = $state<number | null>(null);
	let addRelType = $state('pollination');
	let addError = $state<string | null>(null);
	let addSubmitting = $state(false);

	// Viewport size for the graph canvas
	let containerEl = $state<HTMLElement | null>(null);
	const graphWidth = $derived(containerEl ? Math.min(containerEl.clientWidth, 480) : 360);
	const graphHeight = $derived(Math.round(graphWidth * 1.1));

	async function load() {
		ecologyState.loading = true;
		ecologyState.error = null;
		try {
			const [graph, entries] = await Promise.all([getEcologyWeb(), getJournal()]);
			ecologyState.graph = graph;
			journalEntries = entries;
		} catch (e) {
			ecologyState.error = e instanceof Error ? e.message : String(e);
		} finally {
			ecologyState.loading = false;
		}
	}

	async function submitRelationship() {
		if (addSpeciesA === null || addSpeciesB === null) return;
		if (addSpeciesA === addSpeciesB) {
			addError = 'Please select two different species.';
			return;
		}
		addError = null;
		addSubmitting = true;
		try {
			await addObservedRelationship(addSpeciesA, addSpeciesB, addRelType);
			showAddModal = false;
			addSpeciesA = null;
			addSpeciesB = null;
			addRelType = 'pollination';
			// Reload the graph to show the new edge
			await load();
		} catch (e) {
			addError = e instanceof Error ? e.message : String(e);
		} finally {
			addSubmitting = false;
		}
	}

	onMount(load);
</script>

<svelte:head>
	<title>Ecology Web — Gaia's Journal</title>
</svelte:head>

<div class="ecology-page">
	<div class="page-nav">
		<a href="/journal" class="back-link">&#8592; Journal</a>
		<button class="add-btn" onclick={() => (showAddModal = true)}>+ Add Relationship</button>
	</div>

	<h2 class="page-title">Ecology Web</h2>
	<p class="page-subtitle">The living web of life in your journal</p>

	{#if ecologyState.loading}
		<p class="loading">Loading ecology web…</p>
	{:else if ecologyState.error}
		<div class="error-box">
			<p>{ecologyState.error}</p>
			<button onclick={load} class="retry-btn">Retry</button>
		</div>
	{:else if ecologyState.graph}
		{#if ecologyState.graph.nodes.length === 0}
			<div class="empty-state">
				<p class="empty-icon">&#127807;</p>
				<p class="empty-title">No species yet</p>
				<p class="empty-msg">
					Discover more species to reveal the web of life around you.
				</p>
				<a href="/capture" class="capture-link">Start Capturing</a>
			</div>
		{:else if ecologyState.graph.edges.length === 0}
			<div class="empty-state">
				<p class="empty-icon">&#127807;</p>
				<p class="empty-title">No connections yet</p>
				<p class="empty-msg">
					Discover more species to reveal the web of life around you. Connections
					appear automatically as species with known relationships are added.
				</p>
			</div>
		{:else}
			<!-- Graph container -->
			<div class="graph-container" bind:this={containerEl}>
				<EcologyWeb
					graph={ecologyState.graph}
					width={graphWidth}
					height={graphHeight}
				/>
				<div class="legend-overlay">
					<EcologyLegend />
				</div>
			</div>
			<p class="hint">Tap a species to focus its connections</p>
		{/if}
	{/if}
</div>

<!-- Add Relationship Modal -->
{#if showAddModal}
	<!-- svelte-ignore a11y_click_events_have_key_events -->
	<!-- svelte-ignore a11y_no_static_element_interactions -->
	<div class="modal-backdrop" onclick={() => (showAddModal = false)}>
		<!-- svelte-ignore a11y_click_events_have_key_events -->
		<!-- svelte-ignore a11y_no_static_element_interactions -->
		<div class="modal" onclick={(e) => e.stopPropagation()}>
			<h3 class="modal-title">Add Observed Relationship</h3>

			<label class="field-label" for="species-a">First Species</label>
			<select id="species-a" class="field-select" bind:value={addSpeciesA}>
				<option value={null} disabled>Select species…</option>
				{#each journalEntries as entry}
					<option value={entry.species.id}>{entry.species.common_name}</option>
				{/each}
			</select>

			<label class="field-label" for="rel-type">Relationship</label>
			<select id="rel-type" class="field-select" bind:value={addRelType}>
				{#each RELATIONSHIP_TYPES as rt}
					<option value={rt.value}>{rt.label}</option>
				{/each}
			</select>

			<label class="field-label" for="species-b">Second Species</label>
			<select id="species-b" class="field-select" bind:value={addSpeciesB}>
				<option value={null} disabled>Select species…</option>
				{#each journalEntries as entry}
					<option value={entry.species.id}>{entry.species.common_name}</option>
				{/each}
			</select>

			{#if addError}
				<p class="field-error">{addError}</p>
			{/if}

			<div class="modal-actions">
				<button class="cancel-btn" onclick={() => (showAddModal = false)}>Cancel</button>
				<button
					class="submit-btn"
					onclick={submitRelationship}
					disabled={addSubmitting || addSpeciesA === null || addSpeciesB === null}
				>
					{addSubmitting ? 'Saving…' : 'Add'}
				</button>
			</div>
		</div>
	</div>
{/if}

<style>
	.ecology-page {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
	}

	.page-nav {
		display: flex;
		align-items: center;
		justify-content: space-between;
	}

	.back-link {
		font-size: 0.85rem;
		color: #7a6a5a;
		text-decoration: none;
	}

	.back-link:hover {
		color: #c4956a;
	}

	.add-btn {
		font-size: 0.78rem;
		color: #3a5a3a;
		background: none;
		border: 1px solid #3a5a3a;
		border-radius: 3px;
		padding: 0.2rem 0.6rem;
		cursor: pointer;
		font-family: Georgia, 'Times New Roman', serif;
	}

	.add-btn:hover {
		background: #d8edd8;
	}

	.page-title {
		font-size: 1.2rem;
		font-weight: normal;
		color: #2a2520;
		margin: 0;
	}

	.page-subtitle {
		font-size: 0.82rem;
		color: #7a6a5a;
		font-style: italic;
		margin: 0;
	}

	.loading,
	.hint {
		color: #7a6a5a;
		font-style: italic;
		font-size: 0.82rem;
		text-align: center;
	}

	.error-box {
		background: #f4e0e0;
		border: 1px solid #c4a0a0;
		border-radius: 4px;
		padding: 0.75rem 1rem;
		color: #8a2a2a;
		font-size: 0.9rem;
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.retry-btn {
		padding: 0.3rem 0.8rem;
		background: #3a5a3a;
		border: none;
		border-radius: 3px;
		color: #f4f1ec;
		font-family: Georgia, 'Times New Roman', serif;
		font-size: 0.82rem;
		cursor: pointer;
		align-self: flex-start;
	}

	.empty-state {
		text-align: center;
		padding: 3rem 1rem;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.5rem;
	}

	.empty-icon {
		font-size: 2.5rem;
		line-height: 1;
	}

	.empty-title {
		font-size: 1.05rem;
		color: #3a3025;
	}

	.empty-msg {
		font-size: 0.85rem;
		color: #7a6a5a;
		font-style: italic;
		max-width: 280px;
		line-height: 1.5;
	}

	.capture-link {
		margin-top: 0.5rem;
		padding: 0.4rem 1rem;
		background: #3a5a3a;
		color: #f4f1ec;
		text-decoration: none;
		border-radius: 3px;
		font-size: 0.85rem;
	}

	.capture-link:hover {
		background: #4a7a4a;
	}

	.graph-container {
		position: relative;
		width: 100%;
		overflow: hidden;
	}

	.legend-overlay {
		position: absolute;
		bottom: 12px;
		left: 10px;
		pointer-events: none;
	}

	/* Modal */
	.modal-backdrop {
		position: fixed;
		inset: 0;
		background: rgba(42, 37, 32, 0.5);
		display: flex;
		align-items: center;
		justify-content: center;
		z-index: 100;
		padding: 1rem;
	}

	.modal {
		background: #f4f1ec;
		border: 1px solid #d4c5b3;
		border-radius: 6px;
		padding: 1.25rem;
		width: 100%;
		max-width: 360px;
		display: flex;
		flex-direction: column;
		gap: 0.6rem;
	}

	.modal-title {
		font-size: 1rem;
		font-weight: normal;
		color: #2a2520;
		margin-bottom: 0.25rem;
	}

	.field-label {
		font-size: 0.75rem;
		text-transform: uppercase;
		letter-spacing: 0.08em;
		color: #7a6a5a;
	}

	.field-select {
		width: 100%;
		padding: 0.35rem 0.5rem;
		background: #ebe7e0;
		border: 1px solid #d4c5b3;
		border-radius: 3px;
		font-family: Georgia, 'Times New Roman', serif;
		font-size: 0.85rem;
		color: #2a2520;
	}

	.field-error {
		font-size: 0.82rem;
		color: #8a2a2a;
	}

	.modal-actions {
		display: flex;
		gap: 0.6rem;
		justify-content: flex-end;
		margin-top: 0.25rem;
	}

	.cancel-btn {
		padding: 0.3rem 0.8rem;
		background: none;
		border: 1px solid #c4956a;
		border-radius: 3px;
		color: #7a6a5a;
		font-family: Georgia, 'Times New Roman', serif;
		font-size: 0.82rem;
		cursor: pointer;
	}

	.submit-btn {
		padding: 0.3rem 0.8rem;
		background: #3a5a3a;
		border: none;
		border-radius: 3px;
		color: #f4f1ec;
		font-family: Georgia, 'Times New Roman', serif;
		font-size: 0.82rem;
		cursor: pointer;
	}

	.submit-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.submit-btn:not(:disabled):hover {
		background: #4a7a4a;
	}
</style>
