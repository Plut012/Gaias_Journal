export type ConservationStatus = 'LC' | 'NT' | 'VU' | 'EN' | 'CR' | 'EW' | 'EX';

export interface Species {
	id: number;
	common_name: string;
	scientific_name: string;
	kingdom?: string;
	phylum?: string;
	class?: string;
	order_name?: string;
	family?: string;
	genus?: string;
	conservation?: string;
	pixel_art_path?: string;
	description?: string;
	created_at: string;
}
