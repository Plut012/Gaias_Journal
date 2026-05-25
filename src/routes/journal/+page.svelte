<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { getJournal } from '$lib/api/journal.js';
	import JournalGrid from '$lib/components/JournalGrid.svelte';
	import { journalState, type JournalSortBy } from '$lib/stores/journal.js';

	const KINGDOM_OPTIONS = [
		{ value: '', label: 'All kingdoms' },
		{ value: 'Animalia', label: 'Animals' },
		{ value: 'Plantae', label: 'Plants' },
		{ value: 'Fungi', label: 'Fungi' },
		{ value: 'Chromista', label: 'Chromista' },
		{ value: 'Protozoa', label: 'Protozoa' }
	];

	const SORT_OPTIONS = [
		{ value: 'recent', label: 'Most recent' },
		{ value: 'alphabetical', label: 'A to Z' },
		{ value: 'count', label: 'Most observed' },
		{ value: 'rarity', label: 'Rarest first' }
	];

	async function load() {
		journalState.loading = true;
		journalState.error = null;
		try {
			const kingdom = journalState.filterKingdom || undefined;
			journalState.entries = await getJournal(journalState.sortBy, kingdom);
		} catch (e) {
			journalState.error = e instanceof Error ? e.message : String(e);
		} finally {
			journalState.loading = false;
		}
	}

	async function onSortChange(e: Event) {
		const val = (e.target as HTMLSelectElement).value as JournalSortBy;
		journalState.sortBy = val;
		await load();
	}

	async function onKingdomChange(e: Event) {
		const val = (e.target as HTMLSelectElement).value;
		journalState.filterKingdom = val || null;
		await load();
	}

	function navigateToSpecies(speciesId: number) {
		goto(`/journal/${speciesId}`);
	}

	onMount(load);
</script>

<svelte:head>
	<title>Journal — Gaia's Journal</title>
</svelte:head>

<div class="journal-page">
	<div class="page-header">
		<h2 class="page-title">Field Journal</h2>
		<a href="/" class="back-link">&#8592; Home</a>
	</div>

	<div class="controls">
		<select
			class="control-select"
			value={journalState.filterKingdom ?? ''}
			onchange={onKingdomChange}
		>
			{#each KINGDOM_OPTIONS as opt}
				<option value={opt.value}>{opt.label}</option>
			{/each}
		</select>

		<select class="control-select" value={journalState.sortBy} onchange={onSortChange}>
			{#each SORT_OPTIONS as opt}
				<option value={opt.value}>{opt.label}</option>
			{/each}
		</select>
	</div>

	{#if journalState.loading}
		<p class="loading">Loading journal…</p>
	{:else if journalState.error}
		<div class="error-box">
			<p>Could not load journal: {journalState.error}</p>
			<button onclick={load} class="retry-btn">Retry</button>
		</div>
	{:else}
		<JournalGrid entries={journalState.entries} onSelect={navigateToSpecies} />
	{/if}
</div>

<style>
	.journal-page {
		display: flex;
		flex-direction: column;
		gap: 1rem;
	}

	.page-header {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
	}

	.page-title {
		font-size: 1.2rem;
		font-weight: normal;
		color: #3a3025;
	}

	.back-link {
		font-size: 0.85rem;
		color: #7a6a5a;
		text-decoration: none;
	}

	.back-link:hover {
		color: #c4956a;
	}

	.controls {
		display: flex;
		gap: 0.5rem;
	}

	.control-select {
		flex: 1;
		padding: 0.4rem 0.5rem;
		border: 1px solid #d4c5b3;
		border-radius: 4px;
		background: #faf7f2;
		color: #2a2520;
		font-family: Georgia, 'Times New Roman', serif;
		font-size: 0.85rem;
		cursor: pointer;
	}

	.control-select:focus {
		outline: none;
		border-color: #c4956a;
	}

	.loading {
		color: #7a6a5a;
		font-style: italic;
		text-align: center;
		padding: 2rem 0;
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
		align-items: flex-start;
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
	}

	.retry-btn:hover {
		background: #4a7a4a;
	}
</style>
