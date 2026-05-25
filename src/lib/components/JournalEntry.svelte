<script lang="ts">
	import type { JournalEntryData } from '$lib/types/index.js';
	import ArtPlaceholder from './ArtPlaceholder.svelte';
	import PixelArtFrame from './PixelArtFrame.svelte';
	import SeasonalRing from './SeasonalRing.svelte';

	interface Props {
		entry: JournalEntryData;
		onclick: () => void;
	}

	let { entry, onclick }: Props = $props();

	const { species, observation_count, seasons_observed } = $derived(entry);

	function conservationDotColor(status: string): string {
		switch (status) {
			case 'NT':
				return '#4a6a2a';
			case 'VU':
				return '#6a5a1a';
			case 'EN':
				return '#8a4a1a';
			case 'CR':
				return '#8a2a1a';
			case 'EW':
			case 'EX':
				return '#5a1a5a';
			default:
				return '#5a4a3a';
		}
	}
</script>

<button type="button" class="journal-entry" {onclick}>
	<div class="art-col">
		{#if species.pixel_art_path}
			<PixelArtFrame
				artPath={species.pixel_art_path}
				conservation={species.conservation}
				size={52}
				speciesName={species.common_name}
			/>
		{:else}
			<ArtPlaceholder speciesName={species.common_name} size={52} />
		{/if}
	</div>

	<div class="info-col">
		<span class="common-name">{species.common_name}</span>
		<span class="scientific-name">{species.scientific_name}</span>
		<span class="obs-count">{observation_count} sighting{observation_count !== 1 ? 's' : ''}</span>
	</div>

	<div class="ring-col">
		<SeasonalRing seasons={seasons_observed} size={24} />
		{#if species.conservation && species.conservation !== 'LC'}
			<span
				class="cons-dot"
				style:background-color={conservationDotColor(species.conservation)}
				title={species.conservation}
			></span>
		{/if}
	</div>
</button>

<style>
	.journal-entry {
		display: flex;
		align-items: center;
		gap: 0.65rem;
		background: #faf7f2;
		border: 1px solid #d4c5b3;
		border-radius: 6px;
		padding: 0.6rem 0.75rem;
		cursor: pointer;
		text-align: left;
		width: 100%;
		font-family: Georgia, 'Times New Roman', serif;
		transition:
			border-color 0.15s ease,
			background 0.15s ease;
	}

	.journal-entry:hover {
		border-color: #c4956a;
		background: #fdf5eb;
	}

	.art-col {
		flex-shrink: 0;
	}

	.info-col {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 0.1rem;
	}

	.common-name {
		font-size: 0.9rem;
		font-weight: bold;
		color: #2a2520;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.scientific-name {
		font-size: 0.75rem;
		font-style: italic;
		color: #7a6a5a;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.obs-count {
		font-size: 0.72rem;
		color: #9a8a7a;
	}

	.ring-col {
		flex-shrink: 0;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.2rem;
	}

	.cons-dot {
		display: block;
		width: 7px;
		height: 7px;
		border-radius: 50%;
	}
</style>
