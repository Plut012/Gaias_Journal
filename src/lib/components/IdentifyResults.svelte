<script lang="ts">
	import type { IdentificationResult, SpeciesMatch } from '$lib/types/index.js';
	import SpeciesCard from './SpeciesCard.svelte';

	interface Props {
		result: IdentificationResult;
		selectedMatch: SpeciesMatch | null;
		onSelect: (match: SpeciesMatch) => void;
		onConfirm: () => void;
		isConfirming: boolean;
	}

	let { result, selectedMatch, onSelect, onConfirm, isConfirming }: Props = $props();

	const topMatch = $derived(result.matches[0] ?? null);
	const topIsHighConfidence = $derived(
		topMatch !== null && topMatch.confidence > 0.85
	);
</script>

<div class="identify-results">
	<h2 class="results-heading">Species Matches</h2>
	<p class="results-subheading">
		{result.matches.length} result{result.matches.length === 1 ? '' : 's'} found — select the best match
	</p>

	<ul class="matches-list">
		{#each result.matches as match (match.taxon_id)}
			<li
				class="match-item"
				class:top-match={match === topMatch && topIsHighConfidence}
			>
				<SpeciesCard
					species={match}
					confidence={match.confidence}
					selected={selectedMatch?.taxon_id === match.taxon_id}
					onclick={() => onSelect(match)}
				/>
			</li>
		{/each}
	</ul>

	{#if selectedMatch}
		<div class="confirm-section">
			<p class="confirm-hint">
				Confirm <strong>{selectedMatch.common_name}</strong> as the identified species?
			</p>
			<button
				class="confirm-btn"
				onclick={onConfirm}
				disabled={isConfirming}
			>
				{#if isConfirming}
					Saving…
				{:else}
					Confirm Identification
				{/if}
			</button>
		</div>
	{/if}
</div>

<style>
	.identify-results {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
	}

	.results-heading {
		font-size: 1.2rem;
		color: #3a3530;
		margin: 0;
	}

	.results-subheading {
		font-size: 0.9rem;
		color: #7a6a5a;
		margin: 0;
		font-style: italic;
	}

	.matches-list {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.match-item.top-match :global(.species-card) {
		border-color: #c4956a;
		box-shadow: 0 0 0 2px rgba(196, 149, 106, 0.35);
	}

	.confirm-section {
		margin-top: 0.5rem;
		padding: 1rem;
		background: #ebe7e0;
		border: 1px solid #d4c5b3;
		border-radius: 6px;
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
	}

	.confirm-hint {
		margin: 0;
		font-size: 0.95rem;
		color: #3a3530;
	}

	.confirm-btn {
		padding: 0.75rem 1.25rem;
		background: #3a5a3a;
		border: 1px solid #2a4a2a;
		border-radius: 4px;
		color: #f4f1ec;
		font-family: Georgia, 'Times New Roman', serif;
		font-size: 1rem;
		cursor: pointer;
		transition: background 0.15s ease;
	}

	.confirm-btn:hover:not(:disabled) {
		background: #4a7a4a;
	}

	.confirm-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}
</style>
