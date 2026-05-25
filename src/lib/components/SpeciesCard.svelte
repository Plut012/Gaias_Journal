<script lang="ts">
	import type { Species, SpeciesMatch } from '$lib/types/index.js';
	import ArtPlaceholder from './ArtPlaceholder.svelte';
	import PixelArtFrame from './PixelArtFrame.svelte';

	interface Props {
		species: SpeciesMatch | Species;
		confidence?: number;
		selected?: boolean;
		onclick?: () => void;
	}

	let { species, confidence, selected = false, onclick }: Props = $props();

	// Distinguish between SpeciesMatch and Species at runtime.
	const isMatch = $derived('taxon_id' in species);

	// pixel_art_path only exists on a confirmed Species record.
	const pixelArtPath = $derived(
		!isMatch ? (species as Species).pixel_art_path : undefined
	);

	// Extract taxonomy fields from either type.
	const kingdom = $derived(
		isMatch
			? (species as SpeciesMatch).taxonomy?.kingdom
			: (species as Species).kingdom
	);
	const classField = $derived(
		isMatch
			? (species as SpeciesMatch).taxonomy?.class
			: (species as Species).class
	);
	const orderField = $derived(
		isMatch
			? (species as SpeciesMatch).taxonomy?.order
			: (species as Species).order_name
	);
	const family = $derived(
		isMatch
			? (species as SpeciesMatch).taxonomy?.family
			: (species as Species).family
	);

	const conservationStatus = $derived(
		isMatch
			? (species as SpeciesMatch).conservation_status
			: (species as Species).conservation
	);

	// Build a taxonomy breadcrumb from available ranks.
	const taxonomyParts = $derived(
		[kingdom, classField, orderField, family].filter(Boolean) as string[]
	);

	// Color-code the conservation badge by severity.
	function conservationColor(status: string): string {
		switch (status) {
			case 'LC': return '#2a6a2a';
			case 'NT': return '#4a6a2a';
			case 'VU': return '#6a5a1a';
			case 'EN': return '#8a4a1a';
			case 'CR': return '#8a2a1a';
			case 'EW':
			case 'EX': return '#5a1a5a';
			default:   return '#5a4a3a';
		}
	}
</script>

<!--
	Render as a <button> when clickable (good a11y + avoids tabindex warnings),
	otherwise as a plain <div>.
-->
{#snippet cardContent()}
	<div class="card-body">
		<div class="art-column">
			{#if pixelArtPath}
				<PixelArtFrame
					artPath={pixelArtPath}
					conservation={conservationStatus}
					size={48}
					speciesName={species.common_name}
				/>
			{:else if !isMatch}
				<ArtPlaceholder speciesName={species.common_name} size={48} />
			{/if}
		</div>

		<div class="info-column">
			<div class="card-header">
				<div class="names">
					<span class="common-name">{species.common_name}</span>
					<span class="scientific-name">{species.scientific_name}</span>
				</div>

				<div class="badges">
					{#if confidence !== undefined}
						<span class="confidence-badge">{Math.round(confidence * 100)}%</span>
					{/if}
					{#if conservationStatus}
						<span
							class="conservation-badge"
							style:background-color={conservationColor(conservationStatus)}
						>
							{conservationStatus}
						</span>
					{/if}
				</div>
			</div>

			{#if taxonomyParts.length > 0}
				<div class="taxonomy-breadcrumb">
					{taxonomyParts.join(' › ')}
				</div>
			{/if}
		</div>
	</div>
{/snippet}

{#if onclick}
	<button
		type="button"
		class="species-card species-card-btn"
		class:selected
		{onclick}
	>
		{@render cardContent()}
	</button>
{:else}
	<div class="species-card" class:selected>
		{@render cardContent()}
	</div>
{/if}

<style>
	.species-card {
		background: #faf7f2;
		border: 1px solid #d4c5b3;
		border-radius: 6px;
		padding: 0.75rem 1rem;
		transition: border-color 0.15s ease, background 0.15s ease;
		text-align: left;
		width: 100%;
	}

	.card-body {
		display: flex;
		gap: 0.75rem;
		align-items: flex-start;
	}

	.art-column {
		flex-shrink: 0;
	}

	.info-column {
		flex: 1;
		min-width: 0;
	}

	.species-card.selected {
		border-color: #c4956a;
		background: #fdf5eb;
		box-shadow: 0 0 0 2px rgba(196, 149, 106, 0.25);
	}

	.species-card-btn {
		cursor: pointer;
		font-family: Georgia, 'Times New Roman', serif;
	}

	.species-card-btn:hover {
		border-color: #c4956a;
		background: #fdf5eb;
	}

	.card-header {
		display: flex;
		justify-content: space-between;
		align-items: flex-start;
		gap: 0.5rem;
	}

	.names {
		display: flex;
		flex-direction: column;
		gap: 0.15rem;
	}

	.common-name {
		font-size: 1rem;
		font-weight: bold;
		color: #2a2520;
	}

	.scientific-name {
		font-size: 0.85rem;
		font-style: italic;
		color: #5a4a3a;
	}

	.badges {
		display: flex;
		gap: 0.4rem;
		flex-shrink: 0;
		align-items: center;
	}

	.confidence-badge {
		display: inline-block;
		padding: 2px 8px;
		border-radius: 10px;
		background: #3a5a3a;
		color: #f4f1ec;
		font-size: 0.8rem;
		font-weight: bold;
	}

	.conservation-badge {
		display: inline-block;
		padding: 2px 8px;
		border-radius: 10px;
		color: #f4f1ec;
		font-size: 0.75rem;
		font-weight: bold;
	}

	.taxonomy-breadcrumb {
		margin-top: 0.4rem;
		font-size: 0.75rem;
		color: #8a7a6a;
		font-style: italic;
	}
</style>
