<script lang="ts">
	import { open } from '@tauri-apps/plugin-dialog';
	import { savePhotoFromPath, getLocation } from '$lib/api/capture.js';
	import { captureState } from '$lib/stores/capture.js';

	interface Props {
		onCaptureDone: () => void;
		onBack: () => void;
	}

	let { onCaptureDone, onBack }: Props = $props();

	let isCapturing = $state(false);

	async function handleCapture() {
		if (isCapturing) return;
		isCapturing = true;
		captureState.error = null;

		try {
			// Open a file-picker dialog so the user can choose a photo.
			// On mobile this would be replaced by a camera plugin call.
			const selected = await open({
				multiple: false,
				filters: [{ name: 'Images', extensions: ['jpg', 'jpeg', 'png', 'webp', 'gif'] }]
			});

			if (!selected) {
				// User cancelled the picker — return to idle without error.
				isCapturing = false;
				return;
			}

			// open() with multiple: false returns a string path (not an array).
			const filePath = Array.isArray(selected) ? selected[0] : selected;

			captureState.status = 'capturing';

			// Copy the file into app data and fetch location in parallel.
			const [photo, location] = await Promise.all([
				savePhotoFromPath(filePath),
				getLocation()
			]);

			captureState.photo = photo;
			captureState.location = location;
			captureState.status = 'previewing';

			onCaptureDone();
		} catch (e) {
			captureState.error = e instanceof Error ? e.message : String(e);
			captureState.status = 'idle';
		} finally {
			isCapturing = false;
		}
	}
</script>

<div class="camera-view">
	<div class="viewfinder">
		<div class="viewfinder-inner">
			<p class="viewfinder-hint">
				{#if isCapturing}
					Opening…
				{:else}
					Press the button to select a photo
				{/if}
			</p>
		</div>
	</div>

	{#if captureState.error}
		<p class="capture-error">{captureState.error}</p>
	{/if}

	<div class="controls">
		<button class="back-btn" onclick={onBack} disabled={isCapturing} aria-label="Go back">
			&#8592;
		</button>

		<button
			class="capture-btn"
			onclick={handleCapture}
			disabled={isCapturing}
			aria-label="Capture photo"
		>
			{#if isCapturing}
				<span class="spinner" aria-hidden="true"></span>
			{:else}
				<span class="capture-icon" aria-hidden="true">&#9711;</span>
			{/if}
		</button>

		<!-- Spacer to keep capture button centred -->
		<div class="back-btn-spacer" aria-hidden="true"></div>
	</div>
</div>

<style>
	.camera-view {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 1.5rem;
		padding: 1rem 0;
	}

	.viewfinder {
		width: 100%;
		aspect-ratio: 4 / 3;
		background: #1a1a14;
		border: 2px solid #c4956a;
		border-radius: 8px;
		display: flex;
		align-items: center;
		justify-content: center;
		overflow: hidden;
	}

	.viewfinder-inner {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.5rem;
	}

	.viewfinder-hint {
		color: #9a8a7a;
		font-style: italic;
		font-size: 0.9rem;
		text-align: center;
		padding: 0 1rem;
	}

	.capture-error {
		color: #8a2a2a;
		background: #f4e0e0;
		border: 1px solid #c4a0a0;
		border-radius: 4px;
		padding: 0.5rem 0.75rem;
		font-size: 0.9rem;
		width: 100%;
		text-align: center;
	}

	.controls {
		display: flex;
		align-items: center;
		justify-content: space-between;
		width: 100%;
		padding: 0 1rem;
	}

	.capture-btn {
		width: 5rem;
		height: 5rem;
		border-radius: 50%;
		background: #3a5a3a;
		border: 3px solid #c4956a;
		color: #f4f1ec;
		font-size: 2.5rem;
		display: flex;
		align-items: center;
		justify-content: center;
		cursor: pointer;
		transition:
			transform 0.1s ease,
			background 0.2s ease;
		box-shadow: 0 2px 8px rgba(0, 0, 0, 0.3);
	}

	.capture-btn:hover:not(:disabled) {
		background: #4a7a4a;
		transform: scale(1.04);
	}

	.capture-btn:active:not(:disabled) {
		transform: scale(0.97);
	}

	.capture-btn:disabled {
		opacity: 0.6;
		cursor: not-allowed;
	}

	.capture-icon {
		line-height: 1;
	}

	.back-btn {
		width: 2.5rem;
		height: 2.5rem;
		border-radius: 50%;
		background: #ebe7e0;
		border: 1px solid #d4c5b3;
		color: #5a4a3a;
		font-size: 1.2rem;
		display: flex;
		align-items: center;
		justify-content: center;
		cursor: pointer;
		transition: background 0.15s ease;
	}

	.back-btn:hover:not(:disabled) {
		background: #ddd9d2;
	}

	.back-btn:disabled {
		opacity: 0.4;
		cursor: not-allowed;
	}

	.back-btn-spacer {
		width: 2.5rem;
	}

	@keyframes spin {
		to {
			transform: rotate(360deg);
		}
	}

	.spinner {
		display: block;
		width: 1.5rem;
		height: 1.5rem;
		border: 3px solid rgba(244, 241, 236, 0.3);
		border-top-color: #f4f1ec;
		border-radius: 50%;
		animation: spin 0.8s linear infinite;
	}
</style>
