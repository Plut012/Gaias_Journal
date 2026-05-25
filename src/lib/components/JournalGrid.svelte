<script lang="ts">
	import type { JournalEntryData } from '$lib/types/index.js';
	import JournalEntry from './JournalEntry.svelte';

	interface Props {
		entries: JournalEntryData[];
		onSelect: (speciesId: number) => void;
	}

	let { entries, onSelect }: Props = $props();
</script>

{#if entries.length === 0}
	<div class="empty-state">
		<div class="empty-icon" aria-hidden="true">&#10056;</div>
		<p class="empty-title">Your journal is empty.</p>
		<p class="empty-subtitle">Step outside and discover something.</p>
		<a href="/capture" class="capture-link">New Observation</a>
	</div>
{:else}
	<div class="journal-grid">
		{#each entries as entry (entry.species.id)}
			<JournalEntry {entry} onclick={() => onSelect(entry.species.id)} />
		{/each}
	</div>
{/if}

<style>
	.journal-grid {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 0.6rem;
	}

	/* On very narrow screens, single column */
	@media (max-width: 320px) {
		.journal-grid {
			grid-template-columns: 1fr;
		}
	}

	.empty-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.6rem;
		padding: 3rem 1rem;
		text-align: center;
	}

	.empty-icon {
		font-size: 2.5rem;
		color: #c4956a;
		line-height: 1;
		opacity: 0.6;
	}

	.empty-title {
		font-size: 1.1rem;
		color: #3a3025;
	}

	.empty-subtitle {
		font-size: 0.9rem;
		color: #7a6a5a;
		font-style: italic;
	}

	.capture-link {
		display: inline-block;
		margin-top: 0.5rem;
		padding: 0.6rem 1.5rem;
		background: #3a5a3a;
		border: 1px solid #2a4a2a;
		border-radius: 4px;
		color: #f4f1ec;
		text-decoration: none;
		font-family: Georgia, 'Times New Roman', serif;
		font-size: 0.9rem;
		transition: background 0.15s ease;
	}

	.capture-link:hover {
		background: #4a7a4a;
	}
</style>
