<script lang="ts">
	interface Props {
		seasons: string[];
		size?: number;
		showLabels?: boolean;
	}

	let { seasons, size = 24, showLabels = false }: Props = $props();

	const SEASON_COLORS: Record<string, string> = {
		spring: '#6aaa6a',
		summer: '#8aba3a',
		autumn: '#c4956a',
		winter: '#7a8a9a'
	};

	const SEASON_EMPTY = '#d4cdc4';

	const SEASONS = ['spring', 'summer', 'autumn', 'winter'];

	const LABELS: Record<string, string> = {
		spring: 'Sp',
		summer: 'Su',
		autumn: 'Au',
		winter: 'Wi'
	};

	// Each season occupies a 90-degree arc. We draw four arcs as SVG paths.
	// Arc order: top (spring), right (summer), bottom (autumn), left (winter).
	// Angles in SVG: 0 = 3 o'clock. We start from 12 o'clock = -90 deg.

	const cx = $derived(size / 2);
	const cy = $derived(size / 2);
	const r = $derived((size / 2) * 0.75);
	const strokeWidth = $derived(Math.max(3, size * 0.18));

	function polarToCartesian(angle: number, radius: number) {
		const rad = ((angle - 90) * Math.PI) / 180;
		return {
			x: cx + radius * Math.cos(rad),
			y: cy + radius * Math.sin(rad)
		};
	}

	function arcPath(startAngle: number, endAngle: number): string {
		const start = polarToCartesian(startAngle, r);
		const end = polarToCartesian(endAngle, r);
		return `M ${start.x} ${start.y} A ${r} ${r} 0 0 1 ${end.x} ${end.y}`;
	}

	// The four segments: spring=0-90, summer=90-180, autumn=180-270, winter=270-360
	const segments = $derived(
		SEASONS.map((season, i) => ({
			season,
			path: arcPath(i * 90 + 4, (i + 1) * 90 - 4),
			color: seasons.map((s) => s.toLowerCase()).includes(season)
				? SEASON_COLORS[season]
				: SEASON_EMPTY,
			observed: seasons.map((s) => s.toLowerCase()).includes(season)
		}))
	);

	// Label positions at the midpoint of each arc
	const labelPositions = $derived(
		SEASONS.map((season, i) => {
			const midAngle = i * 90 + 45;
			const labelR = r + strokeWidth / 2 + size * 0.12;
			const pos = polarToCartesian(midAngle, labelR);
			return { season, x: pos.x, y: pos.y };
		})
	);

	const svgSize = $derived(showLabels ? size * 1.5 : size);
	const svgOffset = $derived(showLabels ? size * 0.25 : 0);
</script>

<svg
	width={svgSize}
	height={svgSize}
	viewBox="{-svgOffset} {-svgOffset} {svgSize} {svgSize}"
	role="img"
	aria-label="Seasons observed: {seasons.join(', ') || 'none'}"
>
	{#each segments as seg}
		<path
			d={seg.path}
			fill="none"
			stroke={seg.color}
			stroke-width={strokeWidth}
			stroke-linecap="round"
			opacity={seg.observed ? 1 : 0.4}
		/>
	{/each}

	{#if showLabels}
		{#each labelPositions as lp}
			<text
				x={lp.x}
				y={lp.y}
				text-anchor="middle"
				dominant-baseline="middle"
				font-size={size * 0.18}
				fill="#7a6a5a"
				font-family="Georgia, serif"
			>
				{LABELS[lp.season]}
			</text>
		{/each}
	{/if}
</svg>
