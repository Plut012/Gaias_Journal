<script lang="ts">
	import { convertFileSrc } from '@tauri-apps/api/core';
	import { computeLayout, nodeRadius } from '$lib/utils/ecology-layout.js';
	import type { EcologyGraphData } from '$lib/types/index.js';

	interface Props {
		graph: EcologyGraphData;
		width?: number;
		height?: number;
		onNodeClick?: (speciesId: number) => void;
	}

	let { graph, width = 360, height = 420, onNodeClick }: Props = $props();

	// Edge color by relationship type
	const EDGE_COLORS: Record<string, string> = {
		pollination: '#c4956a',
		predation: '#8a3a3a',
		symbiosis: '#3a6a3a',
		parasitism: '#6a3a6a',
		habitat: '#6a5a3a',
		food_source: '#a06a2a'
	};

	function edgeColor(type: string): string {
		return EDGE_COLORS[type] ?? '#9a8a7a';
	}

	// Focused node state (lifted here so SVG handles clicks)
	let focusedId = $state<number | null>(null);

	// Compute layout when graph data changes
	const positions = $derived(
		computeLayout(
			graph.nodes.map((n) => ({ id: n.species.id, connected_count: n.connected_count })),
			graph.edges,
			width,
			height
		)
	);

	// Set of species IDs connected to focused node (including focused itself)
	const focusedSet = $derived((() => {
		if (focusedId === null) return null;
		const ids = new Set<number>([focusedId]);
		for (const e of graph.edges) {
			if (e.from_species_id === focusedId || e.to_species_id === focusedId) {
				ids.add(e.from_species_id);
				ids.add(e.to_species_id);
			}
		}
		return ids;
	})());

	function handleNodeClick(speciesId: number) {
		if (focusedId === speciesId) {
			focusedId = null;
		} else {
			focusedId = speciesId;
		}
		onNodeClick?.(speciesId);
	}

	function handleSvgClick(e: MouseEvent) {
		// Click on empty SVG space clears focus
		if ((e.target as SVGElement).tagName === 'svg') {
			focusedId = null;
		}
	}

	// Quadratic bezier control point perpendicular to edge midpoint
	function bezierControlPoint(
		x1: number,
		y1: number,
		x2: number,
		y2: number
	): { cx: number; cy: number } {
		const mx = (x1 + x2) / 2;
		const my = (y1 + y2) / 2;
		const dx = x2 - x1;
		const dy = y2 - y1;
		const len = Math.sqrt(dx * dx + dy * dy) || 1;
		// Perpendicular offset — 15% of edge length
		const offset = len * 0.15;
		return {
			cx: mx + ((-dy / len) * offset),
			cy: my + ((dx / len) * offset)
		};
	}

	function initials(name: string): string {
		return name
			.split(' ')
			.slice(0, 2)
			.map((w) => w[0]?.toUpperCase() ?? '')
			.join('');
	}
</script>

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<svg
	{width}
	{height}
	viewBox="0 0 {width} {height}"
	class="ecology-svg"
	onclick={handleSvgClick}
>
	<defs>
		{#each graph.nodes as node}
			{@const pos = positions.get(node.species.id)}
			{#if pos && node.species.pixel_art_path}
				<clipPath id="clip-{node.species.id}">
					<circle cx={pos.x} cy={pos.y} r={nodeRadius(node.connected_count) - 2} />
				</clipPath>
			{/if}
		{/each}
	</defs>

	<!-- Edges -->
	{#each graph.edges as edge}
		{@const fromPos = positions.get(edge.from_species_id)}
		{@const toPos = positions.get(edge.to_species_id)}
		{#if fromPos && toPos}
			{@const cp = bezierControlPoint(fromPos.x, fromPos.y, toPos.x, toPos.y)}
			{@const isActive =
				focusedSet === null ||
				(focusedSet.has(edge.from_species_id) && focusedSet.has(edge.to_species_id))}
			<path
				d="M {fromPos.x},{fromPos.y} Q {cp.cx},{cp.cy} {toPos.x},{toPos.y}"
				fill="none"
				stroke={edgeColor(edge.relationship_type)}
				stroke-width={isActive ? 2 : 1}
				opacity={isActive ? 0.75 : 0.15}
				class="edge"
			/>
		{/if}
	{/each}

	<!-- Nodes -->
	{#each graph.nodes as node}
		{@const pos = positions.get(node.species.id)}
		{#if pos}
			{@const r = nodeRadius(node.connected_count)}
			{@const isActive = focusedSet === null || focusedSet.has(node.species.id)}
			{@const isFocused = focusedId === node.species.id}
			<!-- svelte-ignore a11y_interactive_supports_focus -->
			<g
				class="node"
				opacity={isActive ? 1 : 0.25}
				onclick={(e) => { e.stopPropagation(); handleNodeClick(node.species.id); }}
				role="button"
				aria-label={node.species.common_name}
			>
				<!-- Node background circle -->
				<circle
					cx={pos.x}
					cy={pos.y}
					{r}
					fill="#f4f1ec"
					stroke={isFocused ? '#3a5a3a' : '#c4956a'}
					stroke-width={isFocused ? 2.5 : 1.5}
				/>

				{#if node.species.pixel_art_path}
					<!-- Pixel art clipped to circle -->
					<image
						href={convertFileSrc(node.species.pixel_art_path)}
						x={pos.x - r + 2}
						y={pos.y - r + 2}
						width={(r - 2) * 2}
						height={(r - 2) * 2}
						clip-path="url(#clip-{node.species.id})"
						preserveAspectRatio="xMidYMid meet"
						style="image-rendering: pixelated;"
					/>
				{:else}
					<!-- Fallback initials -->
					<text
						x={pos.x}
						y={pos.y + 5}
						text-anchor="middle"
						font-size={r * 0.55}
						font-family="Georgia, serif"
						fill="#7a6a5a"
					>{initials(node.species.common_name)}</text>
				{/if}

				<!-- Species label below node -->
				<text
					x={pos.x}
					y={pos.y + r + 11}
					text-anchor="middle"
					font-size="9"
					font-family="Georgia, serif"
					fill={isFocused ? '#2a3a2a' : '#5a4a3a'}
				>
					{node.species.common_name.length > 16
						? node.species.common_name.slice(0, 14) + '…'
						: node.species.common_name}
				</text>
			</g>
		{/if}
	{/each}
</svg>

<style>
	.ecology-svg {
		display: block;
		cursor: default;
		user-select: none;
	}

	.node {
		cursor: pointer;
		transition: opacity 0.2s ease;
	}

	.edge {
		transition: opacity 0.2s ease;
	}
</style>
