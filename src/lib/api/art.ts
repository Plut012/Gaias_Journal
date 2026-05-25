import { invoke } from '@tauri-apps/api/core';
import type { ArtResult, ArtStatus } from '$lib/types/index.js';

/**
 * Generate pixel art for a species.
 *
 * Cache-first: returns immediately if art already exists on disk.
 * Otherwise calls the image generation API, saves the result locally,
 * and updates the species record with the file path.
 *
 * Throws if the API key is not configured or a network error occurs.
 */
export async function generatePixelArt(speciesId: number): Promise<ArtResult> {
	return invoke<ArtResult>('generate_pixel_art', { speciesId });
}

/**
 * Return the current art status for a species without triggering generation.
 *
 * Possible states:
 *   "ready"      — art file exists on disk; art_path is set
 *   "none"       — species exists but no art has been generated yet
 *   "generating" — generation is in progress (set by the frontend)
 *   "queued"     — queued for later generation
 *   "failed"     — last generation attempt failed
 */
export async function getArtStatus(speciesId: number): Promise<ArtStatus> {
	return invoke<ArtStatus>('get_art_status', { speciesId });
}
