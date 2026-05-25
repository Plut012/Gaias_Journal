import type { GeoLocation, PhotoData } from '$lib/types/index.js';

export type CaptureStatus = 'idle' | 'capturing' | 'previewing' | 'saving';

/**
 * Svelte 5 rune-based capture state.
 *
 * Exported as a plain object with $state fields so that any component that
 * imports it shares the same reactive state without needing a Svelte store
 * subscription.
 */
export const captureState = (() => {
	let status = $state<CaptureStatus>('idle');
	let photo = $state<PhotoData | null>(null);
	let location = $state<GeoLocation | null>(null);
	let error = $state<string | null>(null);
	let savedObservationId = $state<number | null>(null);

	function reset() {
		status = 'idle';
		photo = null;
		location = null;
		error = null;
		savedObservationId = null;
	}

	return {
		get status() {
			return status;
		},
		set status(v: CaptureStatus) {
			status = v;
		},
		get photo() {
			return photo;
		},
		set photo(v: PhotoData | null) {
			photo = v;
		},
		get location() {
			return location;
		},
		set location(v: GeoLocation | null) {
			location = v;
		},
		get error() {
			return error;
		},
		set error(v: string | null) {
			error = v;
		},
		get savedObservationId() {
			return savedObservationId;
		},
		set savedObservationId(v: number | null) {
			savedObservationId = v;
		},
		reset
	};
})();
