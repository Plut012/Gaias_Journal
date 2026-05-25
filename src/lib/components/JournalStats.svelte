<script lang="ts">
	import type { DetailedJournalStats } from '$lib/types/index.js';

	interface Props {
		stats: DetailedJournalStats;
	}

	let { stats }: Props = $props();

	const kingdoms = $derived(Object.entries(stats.kingdom_breakdown).sort((a, b) => b[1] - a[1]));
	const conservationEntries = $derived(
		Object.entries(stats.conservation_counts).sort((a, b) => b[1] - a[1])
	);

	const CONSERVATION_COLORS: Record<string, string> = {
		LC: '#2a6a2a',
		NT: '#4a6a2a',
		VU: '#6a5a1a',
		EN: '#8a4a1a',
		CR: '#8a2a1a',
		EW: '#5a1a5a',
		EX: '#5a1a5a',
		Unknown: '#9a8a7a'
	};
</script>

<div class="journal-stats">
	<div class="stat-row">
		<div class="stat-box">
			<span class="stat-value">{stats.species_count}</span>
			<span class="stat-label">Species</span>
		</div>
		<div class="stat-box">
			<span class="stat-value">{stats.observation_count}</span>
			<span class="stat-label">Observations</span>
		</div>
	</div>

	{#if kingdoms.length > 0}
		<div class="breakdown-row">
			{#each kingdoms as [kingdom, count]}
				<span class="kingdom-tag">
					{kingdom}: <strong>{count}</strong>
				</span>
			{/each}
		</div>
	{/if}

	{#if conservationEntries.length > 0}
		<div class="conservation-row">
			{#each conservationEntries as [status, count]}
				<span
					class="conservation-tag"
					style:background-color={CONSERVATION_COLORS[status] ?? '#5a4a3a'}
					title={status}
				>
					{status} {count}
				</span>
			{/each}
		</div>
	{/if}
</div>

<style>
	.journal-stats {
		display: flex;
		flex-direction: column;
		gap: 0.6rem;
	}

	.stat-row {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 0.5rem;
	}

	.stat-box {
		background: #ebe7e0;
		border: 1px solid #d4c5b3;
		border-radius: 4px;
		padding: 0.6rem 0.5rem;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.15rem;
	}

	.stat-value {
		font-size: 1.6rem;
		font-weight: bold;
		color: #3a5a3a;
		line-height: 1;
	}

	.stat-label {
		font-size: 0.72rem;
		color: #7a6a5a;
		text-transform: uppercase;
		letter-spacing: 0.08em;
	}

	.breakdown-row {
		display: flex;
		flex-wrap: wrap;
		gap: 0.4rem;
	}

	.kingdom-tag {
		font-size: 0.78rem;
		color: #5a4a3a;
		background: #ebe7e0;
		border: 1px solid #d4c5b3;
		border-radius: 3px;
		padding: 2px 7px;
	}

	.conservation-row {
		display: flex;
		flex-wrap: wrap;
		gap: 0.3rem;
	}

	.conservation-tag {
		font-size: 0.72rem;
		color: #f4f1ec;
		border-radius: 3px;
		padding: 2px 6px;
		font-weight: bold;
	}
</style>
