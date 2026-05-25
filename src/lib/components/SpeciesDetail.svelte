<script lang="ts">
	import type { SpeciesDetailData } from '$lib/types/index.js';
	import ConservationBadge from './ConservationBadge.svelte';
	import ObservationList from './ObservationList.svelte';
	import PixelArtFrame from './PixelArtFrame.svelte';
	import SeasonalRing from './SeasonalRing.svelte';
	import TaxonomyBreadcrumb from './TaxonomyBreadcrumb.svelte';

	interface Props {
		detail: SpeciesDetailData;
		onUpdateNotes?: (id: number, notes: string) => void;
	}

	let { detail, onUpdateNotes }: Props = $props();

	const { species, observations, relationships, seasons_observed } = $derived(detail);
</script>

<div class="species-detail">
	<!-- Art header -->
	<div class="art-header">
		<PixelArtFrame
			artPath={species.pixel_art_path}
			conservation={species.conservation}
			size={128}
			speciesName={species.common_name}
		/>
	</div>

	<!-- Names -->
	<div class="names-block">
		<h2 class="common-name">{species.common_name}</h2>
		<p class="scientific-name">{species.scientific_name}</p>
	</div>

	<!-- Badges row -->
	<div class="badges-row">
		{#if species.conservation}
			<ConservationBadge status={species.conservation} />
		{/if}
	</div>

	<!-- Taxonomy -->
	<div class="section">
		<div class="section-label">Taxonomy</div>
		<TaxonomyBreadcrumb {species} />
	</div>

	<!-- Seasonal ring -->
	<div class="section seasons-section">
		<div class="section-label">Seasons Observed</div>
		<div class="seasonal-display">
			<SeasonalRing seasons={seasons_observed} size={56} showLabels={true} />
			{#if seasons_observed.length === 0}
				<span class="seasons-none">No season data</span>
			{/if}
		</div>
	</div>

	<!-- Description -->
	{#if species.description}
		<div class="section">
			<div class="section-label">About</div>
			<p class="description">{species.description}</p>
		</div>
	{/if}

	<!-- Observations -->
	<div class="section">
		<div class="section-label">
			Observations
			<span class="count-pill">{observations.length}</span>
		</div>
		<ObservationList {observations} {onUpdateNotes} />
	</div>

	<!-- Relationships -->
	{#if relationships.length > 0}
		<div class="section">
			<div class="section-label">Ecology Connections</div>
			<div class="relationships-list">
				{#each relationships as rel}
					<div class="rel-item">
						<span class="rel-type">{rel.relationship_type}</span>
						<span class="rel-separator">with</span>
						<span class="rel-species">{rel.related_species.common_name}</span>
						<span class="rel-source">({rel.source})</span>
					</div>
				{/each}
			</div>
		</div>
	{/if}
</div>

<style>
	.species-detail {
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
	}

	.art-header {
		display: flex;
		justify-content: center;
		padding: 0.5rem 0;
	}

	.names-block {
		text-align: center;
	}

	.common-name {
		font-size: 1.4rem;
		font-weight: normal;
		color: #2a2520;
		margin-bottom: 0.2rem;
	}

	.scientific-name {
		font-size: 1rem;
		font-style: italic;
		color: #7a6a5a;
	}

	.badges-row {
		display: flex;
		justify-content: center;
		gap: 0.5rem;
		flex-wrap: wrap;
	}

	.section {
		border-top: 1px solid #e0dbd4;
		padding-top: 1rem;
	}

	.section-label {
		font-size: 0.75rem;
		text-transform: uppercase;
		letter-spacing: 0.1em;
		color: #9a8a7a;
		margin-bottom: 0.5rem;
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.count-pill {
		display: inline-block;
		background: #e8e3dc;
		border-radius: 10px;
		padding: 1px 7px;
		font-size: 0.75rem;
		color: #5a4a3a;
		text-transform: none;
		letter-spacing: 0;
	}

	.seasons-section .seasonal-display {
		display: flex;
		align-items: center;
		gap: 1rem;
	}

	.seasons-none {
		font-size: 0.82rem;
		color: #9a8a7a;
		font-style: italic;
	}

	.description {
		font-size: 0.9rem;
		color: #3a3025;
		line-height: 1.6;
	}

	.relationships-list {
		display: flex;
		flex-direction: column;
		gap: 0.4rem;
	}

	.rel-item {
		font-size: 0.85rem;
		color: #3a3025;
		display: flex;
		gap: 0.3rem;
		align-items: center;
		flex-wrap: wrap;
	}

	.rel-type {
		color: #5a4a3a;
		font-style: italic;
		text-transform: capitalize;
	}

	.rel-separator {
		color: #9a8a7a;
	}

	.rel-species {
		font-weight: bold;
	}

	.rel-source {
		color: #9a8a7a;
		font-size: 0.78rem;
	}
</style>
