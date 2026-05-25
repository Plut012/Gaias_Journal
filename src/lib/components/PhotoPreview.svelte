<script lang="ts">
	import { convertFileSrc } from '@tauri-apps/api/core';
	import { saveCapture } from '$lib/api/capture.js';
	import { captureState } from '$lib/stores/capture.js';
	import { getSeason } from '$lib/utils/season.js';

	interface Props {
		onIdentify: (observationId: number) => void;
		onRetake: () => void;
	}

	let { onIdentify, onRetake }: Props = $props();

	let isSaving = $state(false);

	// Derive the image URL from the stored photo path.
	const imageUrl = $derived(
		captureState.photo ? convertFileSrc(captureState.photo.file_path) : ''
	);

	// Derive the season from the photo timestamp and location.
	const season = $derived(() => {
		if (!captureState.photo) return 'unknown';
		const ts = new Date(captureState.photo.timestamp);
		const lat = captureState.location?.latitude ?? 51.5; // default northern hemisphere
		return getSeason(ts, lat);
	});

	async function handleIdentify() {
		if (isSaving || !captureState.photo) return;
		isSaving = true;
		captureState.error = null;

		try {
			captureState.status = 'saving';
			const id = await saveCapture(captureState.photo, captureState.location, season());
			captureState.savedObservationId = id;
			onIdentify(id);
		} catch (e) {
			captureState.error = e instanceof Error ? e.message : String(e);
			captureState.status = 'previewing';
		} finally {
			isSaving = false;
		}
	}

	function handleRetake() {
		captureState.status = 'idle';
		captureState.photo = null;
		captureState.error = null;
		onRetake();
	}
</script>

<div class="preview">
	{#if captureState.photo}
		<div class="photo-container">
			<img src={imageUrl} alt="" class="preview-image" />
		</div>

		<div class="meta-row">
			<span class="meta-badge season-badge">{season()}</span>

			{#if captureState.location}
				<span class="meta-badge location-badge">
					{captureState.location.latitude.toFixed(4)}°,
					{captureState.location.longitude.toFixed(4)}°
				</span>
			{:else}
				<span class="meta-badge no-location-badge">No GPS</span>
			{/if}
		</div>

		{#if captureState.error}
			<p class="preview-error">{captureState.error}</p>
		{/if}

		<div class="action-row">
			<button class="retake-btn" onclick={handleRetake} disabled={isSaving}> Retake </button>

			<button class="identify-btn" onclick={handleIdentify} disabled={isSaving}>
				{#if isSaving}
					Saving…
				{:else}
					Identify
				{/if}
			</button>
		</div>
	{:else}
		<p class="no-photo">No photo captured.</p>
	{/if}
</div>

<style>
	.preview {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 1rem;
		padding: 0.5rem 0;
	}

	.photo-container {
		width: 100%;
		border: 2px solid #c4956a;
		border-radius: 8px;
		overflow: hidden;
		background: #1a1a14;
	}

	.preview-image {
		width: 100%;
		display: block;
		object-fit: contain;
		max-height: 60vh;
	}

	.meta-row {
		display: flex;
		gap: 0.5rem;
		flex-wrap: wrap;
		justify-content: center;
	}

	.meta-badge {
		display: inline-block;
		padding: 3px 10px;
		border-radius: 12px;
		font-size: 0.8rem;
		font-style: italic;
	}

	.season-badge {
		background: #d4e8d0;
		color: #2a5a2a;
		text-transform: capitalize;
	}

	.location-badge {
		background: #dde8f0;
		color: #2a4a6a;
	}

	.no-location-badge {
		background: #ebe7e0;
		color: #7a6a5a;
	}

	.preview-error {
		color: #8a2a2a;
		background: #f4e0e0;
		border: 1px solid #c4a0a0;
		border-radius: 4px;
		padding: 0.5rem 0.75rem;
		font-size: 0.9rem;
		width: 100%;
		text-align: center;
	}

	.action-row {
		display: flex;
		gap: 1rem;
		width: 100%;
	}

	.retake-btn,
	.identify-btn {
		flex: 1;
		padding: 0.75rem 1rem;
		border-radius: 4px;
		font-family: Georgia, 'Times New Roman', serif;
		font-size: 1rem;
		cursor: pointer;
		transition: background 0.15s ease;
	}

	.retake-btn {
		background: #ebe7e0;
		border: 1px solid #c4956a;
		color: #5a4a3a;
	}

	.retake-btn:hover:not(:disabled) {
		background: #ddd9d2;
	}

	.identify-btn {
		background: #3a5a3a;
		border: 1px solid #2a4a2a;
		color: #f4f1ec;
	}

	.identify-btn:hover:not(:disabled) {
		background: #4a7a4a;
	}

	.retake-btn:disabled,
	.identify-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.no-photo {
		color: #9a8a7a;
		font-style: italic;
	}
</style>
