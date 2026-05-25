<script lang="ts">
	import { goto } from '$app/navigation';
	import CameraView from '$lib/components/CameraView.svelte';
	import PhotoPreview from '$lib/components/PhotoPreview.svelte';
	import { captureState } from '$lib/stores/capture.js';

	// Reset state when the capture page mounts so a fresh session always starts
	// from CameraView rather than a stale preview.
	captureState.reset();

	function handleCaptureDone() {
		// captureState.status is already set to 'previewing' by CameraView.
	}

	function handleIdentify(_observationId: number) {
		// Observation saved — go home.  Phase 3 will handle navigation to
		// the identification flow instead.
		captureState.reset();
		goto('/');
	}

	function handleRetake() {
		// captureState.status is reset to 'idle' by PhotoPreview.
	}

	function handleBack() {
		captureState.reset();
		goto('/');
	}
</script>

<svelte:head>
	<title>Capture — Gaia's Journal</title>
</svelte:head>

<section class="capture-page">
	{#if captureState.status === 'previewing'}
		<PhotoPreview onIdentify={handleIdentify} onRetake={handleRetake} />
	{:else}
		<CameraView onCaptureDone={handleCaptureDone} onBack={handleBack} />
	{/if}
</section>

<style>
	.capture-page {
		display: flex;
		flex-direction: column;
	}
</style>
