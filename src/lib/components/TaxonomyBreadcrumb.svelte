<script lang="ts">
	import type { Species } from '$lib/types/index.js';

	interface Props {
		species: Species;
	}

	let { species }: Props = $props();

	const ranks = $derived(
		[
			species.kingdom,
			species.class,
			species.order_name,
			species.family,
			species.genus
		].filter(Boolean) as string[]
	);
</script>

{#if ranks.length > 0}
	<div class="taxonomy-breadcrumb">
		{#each ranks as rank, i}
			<span class="rank">{rank}</span>
			{#if i < ranks.length - 1}
				<span class="separator" aria-hidden="true"> › </span>
			{/if}
		{/each}
	</div>
{/if}

<style>
	.taxonomy-breadcrumb {
		font-size: 0.78rem;
		font-style: italic;
		color: #8a7a6a;
		line-height: 1.4;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0;
	}

	.rank {
		white-space: nowrap;
	}

	.separator {
		color: #c4956a;
		margin: 0 2px;
	}
</style>
