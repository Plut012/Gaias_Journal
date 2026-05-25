import { invoke } from '@tauri-apps/api/core';
import type { GeoLocation, PhotoData } from '$lib/types/index.js';

/**
 * Copy a photo from the given local file path into the app data photos
 * directory.  Call this after the user picks a file via the dialog plugin.
 */
export async function savePhotoFromPath(sourcePath: string): Promise<PhotoData> {
	return invoke<PhotoData>('save_photo_from_path', { sourcePath });
}

/**
 * Return the device's current GPS location, or null when unavailable
 * (always null on desktop).
 */
export async function getLocation(): Promise<GeoLocation | null> {
	return invoke<GeoLocation | null>('get_location');
}

/**
 * Persist a pending observation to SQLite and return its row ID.
 * The season string should be calculated on the frontend before calling this.
 */
export async function saveCapture(
	photo: PhotoData,
	location: GeoLocation | null,
	season: string
): Promise<number> {
	return invoke<number>('save_capture', { photo, location, season });
}
