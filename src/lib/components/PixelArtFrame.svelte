<script lang="ts">
	import { convertFileSrc } from '@tauri-apps/api/core';
	import ArtPlaceholder from './ArtPlaceholder.svelte';

	interface Props {
		artPath?: string;
		conservation?: string;
		size?: number;
		speciesName?: string;
	}

	let { artPath, conservation, size = 64, speciesName }: Props = $props();

	// Derive the frame tier from conservation status.
	const frameTier = $derived((() => {
		switch (conservation) {
			case 'EN':
			case 'CR':
				return 'endangered';
			case 'VU':
				return 'rare';
			case 'EW':
			case 'EX':
				return 'extinct';
			default:
				return 'common';
		}
	})());

	// Convert the local file path to a URL the webview can load.
	const imageSrc = $derived(artPath ? convertFileSrc(artPath) : null);
</script>

<div
	class="art-frame frame-{frameTier}"
	style:width="{size}px"
	style:height="{size}px"
>
	{#if imageSrc}
		<img
			src={imageSrc}
			alt={speciesName ?? 'Species pixel art'}
			class="art-image"
			class:extinct-filter={frameTier === 'extinct'}
			width={size}
			height={size}
		/>
	{:else}
		<ArtPlaceholder {speciesName} {size} />
	{/if}
</div>

<style>
	.art-frame {
		display: flex;
		align-items: center;
		justify-content: center;
		border-radius: 4px;
		flex-shrink: 0;
		overflow: hidden;
		position: relative;
	}

	/* Common — earth-tone border, subtle shadow */
	.frame-common {
		border: 2px solid #c4956a;
		box-shadow:
			inset 0 0 4px rgba(196, 149, 106, 0.3),
			0 1px 3px rgba(42, 37, 32, 0.15);
		background: #f4f1ec;
	}

	/* Rare (VU) — gold-accented, slightly thicker */
	.frame-rare {
		border: 3px solid #d4a843;
		box-shadow:
			inset 0 0 5px rgba(212, 168, 67, 0.25),
			0 0 6px rgba(212, 168, 67, 0.35),
			0 1px 3px rgba(42, 37, 32, 0.2);
		background: #fdf7e8;
	}

	/* Endangered (EN/CR) — ornate gold, prominent glow */
	.frame-endangered {
		border: 3px solid #c8922a;
		box-shadow:
			inset 0 0 6px rgba(200, 146, 42, 0.3),
			0 0 10px rgba(200, 146, 42, 0.5),
			0 2px 5px rgba(42, 37, 32, 0.25);
		background: #fdf5e0;
		outline: 1px solid rgba(200, 146, 42, 0.4);
		outline-offset: 2px;
	}

	/* Extinct (EW/EX) — muted, faded */
	.frame-extinct {
		border: 2px solid #9a9088;
		box-shadow:
			inset 0 0 4px rgba(100, 90, 80, 0.2),
			0 1px 2px rgba(42, 37, 32, 0.1);
		background: #edeae6;
		opacity: 0.75;
	}

	.art-image {
		display: block;
		image-rendering: pixelated;
		image-rendering: crisp-edges;
		width: 100%;
		height: 100%;
		object-fit: contain;
	}

	.extinct-filter {
		filter: grayscale(0.7) brightness(0.9);
	}
</style>
