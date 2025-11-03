import { Node, Edge } from "@xyflow/react";

export const EDGE_TYPES = [
  "default",
  "straight",
  "step",
  "smoothstep",
  "simplebezier",
] as const;

export type EdgeType = (typeof EDGE_TYPES)[number];

export type LayoutType = "hierarchical" | "organic" | "circular" | "orthogonal";

export interface LayoutOption {
  id: LayoutType;
  label: string;
  description: string;
  reference: string;
}

export interface GraphPreset {
  id: string;
  label: string;
  description: string;
  layout: LayoutType;
}

// Canvas + node constants kept in config for reuse across the app
export const CANVAS_WIDTH = 1200;
export const CANVAS_HEIGHT = 800;
export const NODE_WIDTH = 180;
export const NODE_HEIGHT = 80;
export const NODE_COUNT = 10;
export const LAYER_HORIZONTAL_SPACING = 220;
export const LAYER_VERTICAL_SPACING = 160;

export const DEFAULT_LAYOUT_CONFIG = {
  canvasWidth: CANVAS_WIDTH,
  canvasHeight: CANVAS_HEIGHT,
  horizontalSpacing: LAYER_HORIZONTAL_SPACING,
  verticalSpacing: LAYER_VERTICAL_SPACING,
  defaultNodeWidth: NODE_WIDTH,
  defaultNodeHeight: NODE_HEIGHT,
};

export const LAYOUT_OPTIONS: LayoutOption[] = [
  {
    id: "hierarchical",
    label: "Hierarchical",
    description:
      "Layered layout that emphasizes a dominant flow direction (source → sink).",
    reference:
      "https://www.yworks.com/pages/interactive-showcase-of-graph-layouts#layout-algorithms",
  },
  {
    id: "organic",
    label: "Organic",
    description:
      "Force-directed layout yielding natural clusters and symmetry.",
    reference:
      "https://www.yworks.com/pages/interactive-showcase-of-graph-layouts#layout-algorithms",
  },
  {
    id: "circular",
    label: "Circular",
    description:
      "Places related groups on circles to highlight cyclical structures.",
    reference:
      "https://www.yworks.com/pages/interactive-showcase-of-graph-layouts#layout-algorithms",
  },
  {
    id: "orthogonal",
    label: "Orthogonal",
    description:
      "Grid-like routing with alternating horizontal/vertical edge segments.",
    reference:
      "https://www.yworks.com/pages/interactive-showcase-of-graph-layouts#layout-algorithms",
  },
];

export const GRAPH_PRESETS: GraphPreset[] = [
  {
    id: "process-flow",
    label: "Linear Process Flow",
    description:
      "Simple sequential flow used by the demo nodes; ideal for hierarchical layout.",
    layout: "hierarchical",
  },
];

// Seeded pseudo-random number generator for reproducible mock data
class SeededRandom {
  private seed: number;

  constructor(seed: number) {
    this.seed = seed;
  }

  next(): number {
    this.seed = (this.seed * 9301 + 49297) % 233280;
    return this.seed / 233280;
  }
}

const random = new SeededRandom(42);

export const nodes: Node[] = Array.from({ length: NODE_COUNT }, (_, i) => ({
  id: `node-${i + 1}`,
  type: "animated",
  data: { label: `Process ${i + 1}` },
  position: {
    x: random.next() * (CANVAS_WIDTH - NODE_WIDTH),
    y: random.next() * (CANVAS_HEIGHT - NODE_HEIGHT),
  },
  style: {
    width: NODE_WIDTH,
    height: NODE_HEIGHT,
  },
}));

export const edges: Edge[] = Array.from({ length: NODE_COUNT - 1 }, (_, i) => ({
  id: `edge-${i + 1}`,
  source: `node-${i + 1}`,
  target: `node-${i + 2}`,
  animated: true,
}));

// Hierarchical graph structure:
// Layer 0: node-1 (root)
// Layer 1: node-2, node-3
// Layer 2: node-4, node-5, node-6
// Layer 3: node-7, node-8, node-9, node-10
export const edgesLikeHierarchical: Edge[] = [
  // Root to first layer
  {
    id: "edge-1",
    source: "node-1",
    target: "node-2",
    animated: true,
  },
  {
    id: "edge-2",
    source: "node-1",
    target: "node-3",
    animated: true,
  },
  // First layer to second layer
  {
    id: "edge-3",
    source: "node-2",
    target: "node-4",
    animated: true,
  },
  {
    id: "edge-4",
    source: "node-2",
    target: "node-5",
    animated: true,
  },
  {
    id: "edge-5",
    source: "node-3",
    target: "node-6",
    animated: true,
  },
  // Second layer to third layer
  {
    id: "edge-6",
    source: "node-4",
    target: "node-7",
    animated: true,
  },
  {
    id: "edge-7",
    source: "node-4",
    target: "node-8",
    animated: true,
  },
  {
    id: "edge-8",
    source: "node-5",
    target: "node-9",
    animated: true,
  },
  {
    id: "edge-9",
    source: "node-6",
    target: "node-10",
    animated: true,
  },
];

// Organic graph structure:
// - Cluster A (nodes 1-4): dense internal connections
// - Cluster B (nodes 5-7): triangular cluster
// - Cluster C (nodes 8-10): ring cluster
// - Bridges between clusters for natural force-directed spacing
export const edgesLikeOrganic: Edge[] = [
  // Cluster A
  {
    id: "organic-edge-1",
    source: "node-1",
    target: "node-2",
    animated: true,
  },
  {
    id: "organic-edge-2",
    source: "node-2",
    target: "node-3",
    animated: true,
  },
  {
    id: "organic-edge-3",
    source: "node-3",
    target: "node-4",
    animated: true,
  },
  {
    id: "organic-edge-4",
    source: "node-4",
    target: "node-1",
    animated: true,
  },
  {
    id: "organic-edge-5",
    source: "node-1",
    target: "node-3",
    animated: true,
  },
  // Cluster B
  {
    id: "organic-edge-6",
    source: "node-5",
    target: "node-6",
    animated: true,
  },
  {
    id: "organic-edge-7",
    source: "node-6",
    target: "node-7",
    animated: true,
  },
  {
    id: "organic-edge-8",
    source: "node-7",
    target: "node-5",
    animated: true,
  },
  // Cluster C
  {
    id: "organic-edge-9",
    source: "node-8",
    target: "node-9",
    animated: true,
  },
  {
    id: "organic-edge-10",
    source: "node-9",
    target: "node-10",
    animated: true,
  },
  {
    id: "organic-edge-11",
    source: "node-10",
    target: "node-8",
    animated: true,
  },
  // Bridges
  {
    id: "organic-edge-12",
    source: "node-3",
    target: "node-5",
    animated: true,
  },
  {
    id: "organic-edge-13",
    source: "node-4",
    target: "node-8",
    animated: true,
  },
  {
    id: "organic-edge-14",
    source: "node-7",
    target: "node-9",
    animated: true,
  },
];

// Circular graph structure with concentric rings:
// - Inner ring (nodes 1-3): fully connected triangle
// - Outer ring (nodes 4-10): heptagon with alternating bridges to inner ring
// - Additional spokes to highlight radial symmetry
export const edgesLikeCircular: Edge[] = [
  // Inner ring triangle
  {
    id: "circular-edge-1",
    source: "node-1",
    target: "node-2",
    animated: true,
  },
  {
    id: "circular-edge-2",
    source: "node-2",
    target: "node-3",
    animated: true,
  },
  {
    id: "circular-edge-3",
    source: "node-3",
    target: "node-1",
    animated: true,
  },
  // Outer ring heptagon
  {
    id: "circular-edge-4",
    source: "node-4",
    target: "node-5",
    animated: true,
  },
  {
    id: "circular-edge-5",
    source: "node-5",
    target: "node-6",
    animated: true,
  },
  {
    id: "circular-edge-6",
    source: "node-6",
    target: "node-7",
    animated: true,
  },
  {
    id: "circular-edge-7",
    source: "node-7",
    target: "node-8",
    animated: true,
  },
  {
    id: "circular-edge-8",
    source: "node-8",
    target: "node-9",
    animated: true,
  },
  {
    id: "circular-edge-9",
    source: "node-9",
    target: "node-10",
    animated: true,
  },
  {
    id: "circular-edge-10",
    source: "node-10",
    target: "node-4",
    animated: true,
  },
  // Inner-to-outer spokes
  {
    id: "circular-edge-11",
    source: "node-1",
    target: "node-4",
    animated: true,
  },
  {
    id: "circular-edge-12",
    source: "node-1",
    target: "node-7",
    animated: true,
  },
  {
    id: "circular-edge-13",
    source: "node-2",
    target: "node-6",
    animated: true,
  },
  {
    id: "circular-edge-14",
    source: "node-2",
    target: "node-9",
    animated: true,
  },
  {
    id: "circular-edge-15",
    source: "node-3",
    target: "node-5",
    animated: true,
  },
  {
    id: "circular-edge-16",
    source: "node-3",
    target: "node-8",
    animated: true,
  },
];

// Orthogonal grid/mesh structure:
// - Top row (nodes 1-3)
// - Middle row (nodes 4-6)
// - Bottom row (nodes 7-10)
// - Horizontal and vertical connections form a grid
// - Diagonal bridges create circuit-board style mesh
export const edgesLikeOrthogonal: Edge[] = [
  // Horizontal rows
  {
    id: "orthogonal-edge-1",
    source: "node-1",
    target: "node-2",
    animated: true,
  },
  {
    id: "orthogonal-edge-2",
    source: "node-2",
    target: "node-3",
    animated: true,
  },
  {
    id: "orthogonal-edge-3",
    source: "node-4",
    target: "node-5",
    animated: true,
  },
  {
    id: "orthogonal-edge-4",
    source: "node-5",
    target: "node-6",
    animated: true,
  },
  {
    id: "orthogonal-edge-5",
    source: "node-7",
    target: "node-8",
    animated: true,
  },
  {
    id: "orthogonal-edge-6",
    source: "node-8",
    target: "node-9",
    animated: true,
  },
  {
    id: "orthogonal-edge-7",
    source: "node-9",
    target: "node-10",
    animated: true,
  },
  // Vertical columns
  {
    id: "orthogonal-edge-8",
    source: "node-1",
    target: "node-4",
    animated: true,
  },
  {
    id: "orthogonal-edge-9",
    source: "node-2",
    target: "node-5",
    animated: true,
  },
  {
    id: "orthogonal-edge-10",
    source: "node-3",
    target: "node-6",
    animated: true,
  },
  {
    id: "orthogonal-edge-11",
    source: "node-4",
    target: "node-7",
    animated: true,
  },
  {
    id: "orthogonal-edge-12",
    source: "node-5",
    target: "node-8",
    animated: true,
  },
  {
    id: "orthogonal-edge-13",
    source: "node-6",
    target: "node-9",
    animated: true,
  },
  {
    id: "orthogonal-edge-14",
    source: "node-8",
    target: "node-10",
    animated: true,
  },
  // Diagonal meshes
  {
    id: "orthogonal-edge-15",
    source: "node-2",
    target: "node-4",
    animated: true,
  },
  {
    id: "orthogonal-edge-16",
    source: "node-3",
    target: "node-5",
    animated: true,
  },
  {
    id: "orthogonal-edge-17",
    source: "node-5",
    target: "node-7",
    animated: true,
  },
  {
    id: "orthogonal-edge-18",
    source: "node-6",
    target: "node-8",
    animated: true,
  },
];

function cloneEdges(list: Edge[]): Edge[] {
  return list.map((edge) => ({ ...edge }));
}

export function getEdgesForLayout(layoutType: LayoutType): Edge[] {
  switch (layoutType) {
    case "hierarchical":
      return cloneEdges(edgesLikeHierarchical);
    case "organic":
      return cloneEdges(edgesLikeOrganic);
    case "circular":
      return cloneEdges(edgesLikeCircular);
    case "orthogonal":
      return cloneEdges(edgesLikeOrthogonal);
    default:
      return cloneEdges(edges);
  }
}
