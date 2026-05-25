<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/stores';
	import { generatePixelArt } from '$lib/api/art.js';
	import { identifySpecies, confirmIdentification, queueIdentification } from '$lib/api/identify.js';
	import IdentifyResults from '$lib/components/IdentifyResults.svelte';
	import { identifyState } from '$lib/stores/identify.js';
	import type { SpeciesMatch } from '$lib/types/index.js';
	import { onMount } from 'svelte';

	const observationId = $derived(Number($page.params.id));

	onMount(() => {
		identifyState.reset();
		startIdentification();
	});

	async function startIdentification() {
		identifyState.status = 'identifying';
		identifyState.error = null;

		try {
			const result = await identifySpecies(observationId);
			identifyState.result = result;
			identifyState.status = 'results';
		} catch (e) {
			identifyState.error = e instanceof Error ? e.message : String(e);
			identifyState.status = 'error';
		}
	}

	function handleSelectMatch(match: SpeciesMatch) {
		identifyState.selectedMatch = match;
	}

	async function handleConfirm() {
		if (!identifyState.selectedMatch) return;
		identifyState.status = 'confirming';

		try {
			const species = await confirmIdentification(observationId, identifyState.selectedMatch);
			// Fire art generation in the background — don't await, don't block navigation.
			generatePixelArt(species.id).catch(() => {
				// Art generation failure is non-fatal; the placeholder will show instead.
			});
			identifyState.reset();
			goto('/');
		} catch (e) {
			identifyState.error = e instanceof Error ? e.message : String(e);
			identifyState.status = 'error';
		}
	}

	async function handleQueueForLater() {
		try {
			await queueIdentification(observationId);
		} catch {
			// Best-effort — even if queue fails, we still go home.
		}
		identifyState.reset();
		goto('/');
	}

	function handleBack() {
		identifyState.reset();
		goto('/');
	}
</script>

<svelte:head>
	<title>Identify Species — Gaia's Journal</title>
</svelte:head>

<section class="identify-page">
	<header class="page-header">
		<button class="back-btn" onclick={handleBack}>← Back</button>
		<h1 class="page-title">Identify Species</h1>
	</header>

	{#if identifyState.status === 'identifying'}
		<div class="loading-state">
			<div class="spinner" aria-hidden="true"></div>
			<p>Consulting iNaturalist…</p>
		</div>

	{:else if identifyState.status === 'results' || identifyState.status === 'confirming'}
		{#if identifyState.result && identifyState.result.matches.length > 0}
			<IdentifyResults
				result={identifyState.result}
				selectedMatch={identifyState.selectedMatch}
				onSelect={handleSelectMatch}
				onConfirm={handleConfirm}
				isConfirming={identifyState.status === 'confirming'}
			/>
		{:else}
			<div class="empty-state">
				<p>No species matches found for this photo.</p>
				<button class="queue-btn" onclick={handleQueueForLater}>Queue for Later</button>
			</div>
		{/if}

	{:else if identifyState.status === 'error'}
		<div class="error-state">
			<p class="error-message">{identifyState.error}</p>
			<p class="error-hint">Unable to identify species right now.</p>
			<div class="error-actions">
				<button class="retry-btn" onclick={startIdentification}>Try Again</button>
				<button class="queue-btn" onclick={handleQueueForLater}>Queue for Later</button>
			</div>
		</div>
	{/if}
</section>

<style>
	.identify-page {
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
		padding-bottom: 2rem;
	}

	.page-header {
		display: flex;
		align-items: center;
		gap: 0.75rem;
	}

	.page-title {
		font-size: 1.3rem;
		color: #3a3530;
		margin: 0;
	}

	.back-btn {
		background: none;
		border: none;
		color: #c4956a;
		font-family: Georgia, 'Times New Roman', serif;
		font-size: 0.95rem;
		cursor: pointer;
		padding: 0.25rem 0;
		transition: color 0.15s ease;
	}

	.back-btn:hover {
		color: #a07a55;
	}

	/* Loading state */
	.loading-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 1rem;
		padding: 3rem 0;
		color: #7a6a5a;
		font-style: italic;
	}

	.spinner {
		width: 36px;
		height: 36px;
		border: 3px solid #d4c5b3;
		border-top-color: #c4956a;
		border-radius: 50%;
		animation: spin 0.8s linear infinite;
	}

	@keyframes spin {
		to { transform: rotate(360deg); }
	}

	/* Error state */
	.error-state {
		background: #f4e0e0;
		border: 1px solid #c4a0a0;
		border-radius: 6px;
		padding: 1.25rem;
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
	}

	.error-message {
		color: #8a2a2a;
		font-size: 0.9rem;
		margin: 0;
		word-break: break-word;
	}

	.error-hint {
		color: #6a3a3a;
		font-size: 0.85rem;
		font-style: italic;
		margin: 0;
	}

	.error-actions {
		display: flex;
		gap: 0.75rem;
	}

	/* Empty state */
	.empty-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 1rem;
		padding: 2rem 0;
		color: #7a6a5a;
		font-style: italic;
	}

	/* Shared button styles */
	.retry-btn,
	.queue-btn {
		padding: 0.6rem 1.25rem;
		border-radius: 4px;
		font-family: Georgia, 'Times New Roman', serif;
		font-size: 0.95rem;
		cursor: pointer;
		transition: background 0.15s ease;
	}

	.retry-btn {
		background: #3a5a3a;
		border: 1px solid #2a4a2a;
		color: #f4f1ec;
	}

	.retry-btn:hover {
		background: #4a7a4a;
	}

	.queue-btn {
		background: #ebe7e0;
		border: 1px solid #c4956a;
		color: #5a4a3a;
	}

	.queue-btn:hover {
		background: #ddd9d2;
	}
</style>
