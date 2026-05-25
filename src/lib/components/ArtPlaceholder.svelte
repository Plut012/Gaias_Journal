<script lang="ts">
	interface Props {
		speciesName?: string;
		size?: number;
		generating?: boolean;
	}

	let { speciesName, size = 64, generating = false }: Props = $props();
</script>

<div class="placeholder-wrapper" style:width="{size}px">
	<div
		class="placeholder-frame"
		class:pulsing={generating}
		style:width="{size}px"
		style:height="{size}px"
	>
		<span class="placeholder-icon" aria-hidden="true">✿</span>
	</div>
	{#if speciesName}
		<span class="placeholder-label">{speciesName}</span>
	{/if}
</div>

<style>
	.placeholder-wrapper {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.3rem;
	}

	.placeholder-frame {
		background: #f4f1ec;
		border: 2px solid #c4956a;
		border-radius: 4px;
		display: flex;
		align-items: center;
		justify-content: center;
		box-shadow: inset 0 0 6px rgba(196, 149, 106, 0.2);
		flex-shrink: 0;
	}

	.placeholder-frame.pulsing {
		animation: gentle-pulse 1.8s ease-in-out infinite;
	}

	@keyframes gentle-pulse {
		0%, 100% { opacity: 1; }
		50% { opacity: 0.55; }
	}

	.placeholder-icon {
		font-size: calc(var(--icon-size, 1.4rem));
		color: #c4956a;
		opacity: 0.6;
		line-height: 1;
	}

	.placeholder-label {
		font-family: Georgia, 'Times New Roman', serif;
		font-size: 0.7rem;
		font-style: italic;
		color: #7a6a5a;
		text-align: center;
		max-width: 100%;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
</style>
