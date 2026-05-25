import type { Season } from '$lib/types/index.js';

/**
 * Determine the astronomical season for a given timestamp and latitude.
 *
 * Uses astronomical (not meteorological) seasons:
 *   Spring:  Mar 20 – Jun 20
 *   Summer:  Jun 21 – Sep 21
 *   Autumn:  Sep 22 – Dec 20
 *   Winter:  Dec 21 – Mar 19
 *
 * Southern hemisphere seasons are the mirror image (6-month inversion).
 */
export function getSeason(timestamp: Date, latitude: number): Season {
	const month = timestamp.getMonth(); // 0-indexed: 0 = January
	const day = timestamp.getDate();

	let season: Season;

	if ((month === 2 && day >= 20) || month === 3 || month === 4 || (month === 5 && day <= 20)) {
		season = 'spring';
	} else if (
		(month === 5 && day >= 21) ||
		month === 6 ||
		month === 7 ||
		(month === 8 && day <= 21)
	) {
		season = 'summer';
	} else if (
		(month === 8 && day >= 22) ||
		month === 9 ||
		month === 10 ||
		(month === 11 && day <= 20)
	) {
		season = 'autumn';
	} else {
		season = 'winter';
	}

	// Invert for southern hemisphere
	if (latitude < 0) {
		const inversion: Record<Season, Season> = {
			spring: 'autumn',
			summer: 'winter',
			autumn: 'spring',
			winter: 'summer'
		};
		season = inversion[season];
	}

	return season;
}
