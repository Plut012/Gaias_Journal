/**
 * Simple force-directed layout for the ecology web graph.
 *
 * No external dependencies. Pre-computed — not animated — for performance on mobile.
 * Circle initial positions → N iterations of repulsion/attraction/gravity/damping.
 */

interface LayoutNode {
	id: number;
	x: number;
	y: number;
	vx: number;
	vy: number;
	radius: number;
}

interface LayoutEdge {
	source: number;
	target: number;
}

const BASE_RADIUS = 24;
const MAX_EXTRA_RADIUS = 14;

function nodeRadius(connectedCount: number): number {
	return BASE_RADIUS + Math.min(connectedCount * 3, MAX_EXTRA_RADIUS);
}

/**
 * Compute a stable force-directed layout for the given nodes and edges.
 *
 * @param nodes    Species nodes with their connection counts.
 * @param edges    Edges referencing species IDs.
 * @param width    Canvas width in pixels.
 * @param height   Canvas height in pixels.
 * @param iterations  Number of simulation steps (default 150).
 * @returns  Map from species ID to final {x, y} centre position.
 */
export function computeLayout(
	nodes: { id: number; connected_count: number }[],
	edges: { from_species_id: number; to_species_id: number }[],
	width: number,
	height: number,
	iterations = 150
): Map<number, { x: number; y: number }> {
	if (nodes.length === 0) return new Map();

	const cx = width / 2;
	const cy = height / 2;

	// Initialise nodes in a circle to avoid degenerate starting configuration.
	const layoutNodes: LayoutNode[] = nodes.map((n, i) => {
		const angle = (2 * Math.PI * i) / nodes.length;
		const initRadius = Math.min(width, height) * 0.32;
		return {
			id: n.id,
			x: cx + initRadius * Math.cos(angle),
			y: cy + initRadius * Math.sin(angle),
			vx: 0,
			vy: 0,
			radius: nodeRadius(n.connected_count)
		};
	});

	const nodeMap = new Map<number, LayoutNode>(layoutNodes.map((n) => [n.id, n]));

	const layoutEdges: LayoutEdge[] = edges.map((e) => ({
		source: e.from_species_id,
		target: e.to_species_id
	}));

	// Simulation parameters
	const repulsionStrength = 2800;
	const attractionStrength = 0.04;
	const restLength = Math.min(width, height) * 0.28;
	const gravityStrength = 0.018;
	let damping = 0.82;

	for (let iter = 0; iter < iterations; iter++) {
		// Increase damping over time to settle the layout.
		damping = 0.82 + (0.16 * iter) / iterations;

		// Reset forces.
		for (const n of layoutNodes) {
			n.vx = 0;
			n.vy = 0;
		}

		// Repulsion: all pairs push apart (Coulomb).
		for (let i = 0; i < layoutNodes.length; i++) {
			for (let j = i + 1; j < layoutNodes.length; j++) {
				const a = layoutNodes[i];
				const b = layoutNodes[j];
				const dx = b.x - a.x;
				const dy = b.y - a.y;
				const distSq = dx * dx + dy * dy || 0.01;
				const dist = Math.sqrt(distSq);
				const force = repulsionStrength / distSq;
				const fx = (force * dx) / dist;
				const fy = (force * dy) / dist;
				a.vx -= fx;
				a.vy -= fy;
				b.vx += fx;
				b.vy += fy;
			}
		}

		// Attraction: connected nodes pull together (Hooke).
		for (const edge of layoutEdges) {
			const a = nodeMap.get(edge.source);
			const b = nodeMap.get(edge.target);
			if (!a || !b) continue;
			const dx = b.x - a.x;
			const dy = b.y - a.y;
			const dist = Math.sqrt(dx * dx + dy * dy) || 0.01;
			const stretch = dist - restLength;
			const force = attractionStrength * stretch;
			const fx = (force * dx) / dist;
			const fy = (force * dy) / dist;
			a.vx += fx;
			a.vy += fy;
			b.vx -= fx;
			b.vy -= fy;
		}

		// Centre gravity: gentle pull toward canvas centre.
		for (const n of layoutNodes) {
			n.vx += (cx - n.x) * gravityStrength;
			n.vy += (cy - n.y) * gravityStrength;
		}

		// Integrate and apply boundary clamping.
		const margin = BASE_RADIUS + MAX_EXTRA_RADIUS + 4;
		for (const n of layoutNodes) {
			n.x += n.vx * (1 - damping);
			n.y += n.vy * (1 - damping);
			n.x = Math.max(margin, Math.min(width - margin, n.x));
			n.y = Math.max(margin, Math.min(height - margin, n.y));
		}
	}

	const result = new Map<number, { x: number; y: number }>();
	for (const n of layoutNodes) {
		result.set(n.id, { x: n.x, y: n.y });
	}
	return result;
}

/**
 * Get the display radius for a node given its connection count.
 */
export { nodeRadius };
