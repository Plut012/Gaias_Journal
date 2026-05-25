<script lang="ts">
	import { onMount } from 'svelte';
	import { getStats } from '$lib/api/tauri.js';
	import type { JournalStats } from '$lib/types/index.js';

	let stats: JournalStats | null = null;
	let error = '';

	onMount(async () => {
		try {
			stats = await getStats();
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		}
	});
</script>

<svelte:head>
	<title>Gaia's Journal</title>
</svelte:head>

<section class="home">
	<div class="welcome">
		<p class="subtitle">A record of the living world around you.</p>
	</div>

	{#if error}
		<p class="stat-error">Could not load stats: {error}</p>
	{:else if stats}
		<div class="stats-grid">
			<div class="stat-card">
				<span class="stat-value">{stats.species_count}</span>
				<span class="stat-label">Species</span>
			</div>
			<div class="stat-card">
				<span class="stat-value">{stats.observation_count}</span>
				<span class="stat-label">Observations</span>
			</div>
			<div class="stat-card">
				<span class="stat-value">{stats.relationship_count}</span>
				<span class="stat-label">Relationships</span>
			</div>
		</div>
	{:else}
		<p class="loading">Loading journal…</p>
	{/if}

	<div class="cta">
		<p class="cta-text">Go outside. Look closely.</p>
		<div class="cta-buttons">
			<a href="/capture" class="capture-link">New Observation</a>
			<a href="/journal" class="journal-link">View Journal</a>
		</div>
	</div>
</section>

<style>
	.home {
		display: flex;
		flex-direction: column;
		gap: 2rem;
	}

	.welcome {
		text-align: center;
	}

	.subtitle {
		font-size: 1rem;
		color: #7a6a5a;
		font-style: italic;
	}

	.stats-grid {
		display: grid;
		grid-template-columns: repeat(3, 1fr);
		gap: 0.75rem;
	}

	.stat-card {
		background: #ebe7e0;
		border: 1px solid #d4c5b3;
		border-radius: 4px;
		padding: 1rem 0.5rem;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.25rem;
	}

	.stat-value {
		font-size: 2rem;
		font-weight: bold;
		color: #3a5a3a;
		line-height: 1;
	}

	.stat-label {
		font-size: 0.75rem;
		color: #7a6a5a;
		text-transform: uppercase;
		letter-spacing: 0.08em;
	}

	.loading {
		color: #7a6a5a;
		font-style: italic;
		text-align: center;
	}

	.stat-error {
		color: #8a2a2a;
		font-size: 0.9rem;
		background: #f4e0e0;
		border: 1px solid #c4a0a0;
		border-radius: 4px;
		padding: 0.5rem 0.75rem;
	}

	.cta {
		text-align: center;
		margin-top: 1rem;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 1rem;
	}

	.cta-text {
		font-size: 0.95rem;
		color: #5a7a5a;
		font-style: italic;
	}

	.cta-buttons {
		display: flex;
		gap: 0.75rem;
		flex-wrap: wrap;
		justify-content: center;
	}

	.capture-link {
		display: inline-block;
		padding: 0.75rem 2rem;
		background: #3a5a3a;
		border: 1px solid #2a4a2a;
		border-radius: 4px;
		color: #f4f1ec;
		text-decoration: none;
		font-family: Georgia, 'Times New Roman', serif;
		font-size: 1rem;
		transition: background 0.15s ease;
	}

	.capture-link:hover {
		background: #4a7a4a;
	}

	.journal-link {
		display: inline-block;
		padding: 0.75rem 2rem;
		background: transparent;
		border: 1px solid #c4956a;
		border-radius: 4px;
		color: #5a4a3a;
		text-decoration: none;
		font-family: Georgia, 'Times New Roman', serif;
		font-size: 1rem;
		transition:
			background 0.15s ease,
			color 0.15s ease;
	}

	.journal-link:hover {
		background: #f0ebe4;
		color: #3a3025;
	}
</style>
