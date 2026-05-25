export type Season = 'spring' | 'summer' | 'autumn' | 'winter';

export interface Observation {
	id: number;
	species_id: number;
	photo_path: string;
	latitude?: number;
	longitude?: number;
	altitude?: number;
	timestamp: string;
	season?: string;
	notes?: string;
	weather?: string;
	pending_sync: boolean;
}

export interface PhotoData {
	file_path: string;
	timestamp: string;
	width: number;
	height: number;
}

export interface GeoLocation {
	latitude: number;
	longitude: number;
	altitude?: number;
	accuracy?: number;
}

export interface CaptureResult {
	photo: PhotoData;
	location: GeoLocation | null;
	season: string;
}
