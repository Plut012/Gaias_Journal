<script lang="ts">
	const LEGEND = [
		{ type: 'pollination', label: 'Pollination', color: '#c4956a' },
		{ type: 'predation', label: 'Predation', color: '#8a3a3a' },
		{ type: 'symbiosis', label: 'Symbiosis', color: '#3a6a3a' },
		{ type: 'parasitism', label: 'Parasitism', color: '#6a3a6a' },
		{ type: 'habitat', label: 'Habitat', color: '#6a5a3a' },
		{ type: 'food_source', label: 'Food Source', color: '#a06a2a' }
	];
</script>

<div class="legend">
	<div class="legend-title">Relationships</div>
	{#each LEGEND as item}
		<div class="legend-item">
			<span class="dot" style:background={item.color}></span>
			<span class="legend-label">{item.label}</span>
		</div>
	{/each}
</div>

<style>
	.legend {
		background: rgba(244, 241, 236, 0.92);
		border: 1px solid #d4c5b3;
		border-radius: 5px;
		padding: 0.5rem 0.7rem;
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		min-width: 120px;
	}

	.legend-title {
		font-size: 0.68rem;
		text-transform: uppercase;
		letter-spacing: 0.08em;
		color: #9a8a7a;
		margin-bottom: 0.15rem;
	}

	.legend-item {
		display: flex;
		align-items: center;
		gap: 0.4rem;
	}

	.dot {
		display: inline-block;
		width: 9px;
		height: 9px;
		border-radius: 50%;
		flex-shrink: 0;
	}

	.legend-label {
		font-size: 0.75rem;
		color: #3a3025;
	}
</style>
