<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/stores';
	import { addObservationNotes, getSpeciesDetail } from '$lib/api/journal.js';
	import SpeciesDetail from '$lib/components/SpeciesDetail.svelte';
	import type { SpeciesDetailData } from '$lib/types/index.js';

	let detail = $state<SpeciesDetailData | null>(null);
	let loading = $state(true);
	let error = $state<string | null>(null);

	const speciesId = $derived(Number($page.params.id));

	async function load() {
		loading = true;
		error = null;
		try {
			detail = await getSpeciesDetail(speciesId);
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		} finally {
			loading = false;
		}
	}

	async function handleUpdateNotes(observationId: number, notes: string) {
		try {
			await addObservationNotes(observationId, notes);
		} catch (e) {
			// Non-fatal: log but don't crash the page.
			console.error('Failed to save notes:', e);
		}
	}

	onMount(load);
</script>

<svelte:head>
	<title>{detail ? detail.species.common_name : 'Species'} — Gaia's Journal</title>
</svelte:head>

<div class="detail-page">
	<div class="page-nav">
		<a href="/journal" class="back-link">&#8592; Journal</a>
	</div>

	{#if loading}
		<p class="loading">Loading…</p>
	{:else if error}
		<div class="error-box">
			<p>Could not load species: {error}</p>
			<button onclick={load} class="retry-btn">Retry</button>
		</div>
	{:else if detail}
		<SpeciesDetail {detail} onUpdateNotes={handleUpdateNotes} />
	{/if}
</div>

<style>
	.detail-page {
		display: flex;
		flex-direction: column;
		gap: 1rem;
	}

	.page-nav {
		display: flex;
		align-items: center;
	}

	.back-link {
		font-size: 0.85rem;
		color: #7a6a5a;
		text-decoration: none;
	}

	.back-link:hover {
		color: #c4956a;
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
