<script lang="ts">
	import { onMount } from 'svelte';
	import { initDatabase } from '$lib/api/tauri.js';

	let dbReady = $state(false);
	let dbError = $state('');

	onMount(async () => {
		try {
			await initDatabase();
			dbReady = true;
		} catch (e) {
			dbError = e instanceof Error ? e.message : String(e);
		}
	});

	let { children } = $props();
</script>

<div class="app-frame">
	<header class="app-header">
		<div class="header-ornament left" aria-hidden="true">&#10022;</div>
		<a href="/" class="app-title-link">
			<h1 class="app-title">Gaia's Journal</h1>
		</a>
		<div class="header-ornament right" aria-hidden="true">&#10022;</div>
	</header>
	<nav class="app-nav">
		<a href="/journal" class="nav-link">Journal</a>
		<span class="nav-sep" aria-hidden="true">·</span>
		<a href="/capture" class="nav-link">Capture</a>
		<span class="nav-sep" aria-hidden="true">·</span>
		<a href="/ecology" class="nav-link">Ecology</a>
	</nav>

	<main class="app-content">
		{#if dbError}
			<p class="db-error">Database error: {dbError}</p>
		{:else if !dbReady}
			<p class="loading">Opening journal…</p>
		{:else}
			{@render children()}
		{/if}
	</main>

	<footer class="app-footer">
		<span class="footer-text">A record of the living world</span>
	</footer>
</div>

<style>
	:global(*) {
		margin: 0;
		padding: 0;
		box-sizing: border-box;
	}

	:global(body) {
		background: #f4f1ec;
		color: #2a2520;
		font-family: Georgia, 'Times New Roman', serif;
		min-height: 100vh;
	}

	.app-frame {
		display: flex;
		flex-direction: column;
		min-height: 100vh;
		max-width: 480px;
		margin: 0 auto;
		border-left: 2px solid #c4956a;
		border-right: 2px solid #c4956a;
	}

	.app-header {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 0.75rem;
		padding: 1.25rem 1rem 1rem;
		border-bottom: 2px solid #c4956a;
		background: #ebe7e0;
	}

	.app-title-link {
		text-decoration: none;
	}

	.app-title {
		font-size: 1.5rem;
		font-weight: normal;
		color: #3a3025;
		letter-spacing: 0.05em;
	}

	.app-title-link:hover .app-title {
		color: #5a4a3a;
	}

	.header-ornament {
		color: #c4956a;
		font-size: 1.2rem;
		line-height: 1;
	}

	.app-nav {
		display: flex;
		justify-content: center;
		align-items: center;
		gap: 0.5rem;
		padding: 0.4rem 1rem;
		background: #e8e4dc;
		border-bottom: 1px solid #d4c5b3;
	}

	.nav-link {
		font-size: 0.82rem;
		color: #7a6a5a;
		text-decoration: none;
		letter-spacing: 0.05em;
		padding: 0.1rem 0.3rem;
		transition: color 0.1s ease;
	}

	.nav-link:hover {
		color: #c4956a;
	}

	.nav-sep {
		color: #c4956a;
		font-size: 0.7rem;
	}

	.app-content {
		flex: 1;
		padding: 1.5rem 1rem;
	}

	.loading {
		color: #7a6a5a;
		font-style: italic;
		text-align: center;
		margin-top: 2rem;
	}

	.db-error {
		color: #8a2a2a;
		background: #f4e0e0;
		border: 1px solid #c4a0a0;
		border-radius: 4px;
		padding: 0.75rem 1rem;
		margin-top: 1rem;
		font-size: 0.9rem;
	}

	.app-footer {
		padding: 0.75rem 1rem;
		border-top: 1px solid #d4c5b3;
		text-align: center;
	}

	.footer-text {
		font-size: 0.8rem;
		color: #9a8a7a;
		font-style: italic;
	}
</style>
