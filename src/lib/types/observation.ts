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
