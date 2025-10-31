import { Node, Edge } from "@xyflow/react";

export const EDGE_TYPES = [
  "default",
  "straight",
  "step",
  "smoothstep",
  "simplebezier",
] as const;

export type EdgeType = (typeof EDGE_TYPES)[number];

export type LayoutType =
  | "hierarchical"
  | "tree"
  | "organic"
  | "circular"
  | "radial"
  | "orthogonal";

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
    id: "tree",
    label: "Tree",
    description:
      "Classical rooted tree layout with ordered children per level.",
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
    id: "radial",
    label: "Radial",
    description:
      "Concentric circles radiating from a root layer for radial depth.",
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

export const edgesLikeHierarchical: Edge[] = [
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
  {
    id: "edge-10",
    source: "node-1",
    target: "node-10",
    animated: true,
  },
  {
    id: "edge-11",
    source: "node-3",
    target: "node-9",
    animated: true,
  },
];
