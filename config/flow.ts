import { Node, Edge } from "@xyflow/react";

// Seeded pseudo-random number generator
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

// Node dimensions (same width and height for all nodes)
export const NODE_WIDTH = 180;
export const NODE_HEIGHT = 80;

// Generate 10 nodes with random positions
export const nodes: Node[] = Array.from({ length: 10 }, (_, i) => ({
  id: `node-${i + 1}`,
  type: "default",
  data: { label: `Process ${i + 1}` },
  position: {
    x: random.next() * 800, // Random x between 0-800
    y: random.next() * 600, // Random y between 0-600
  },
  style: {
    width: NODE_WIDTH,
    height: NODE_HEIGHT,
  },
}));

// Create sequential process flow edges (1->2->3->...->10)
export const edges: Edge[] = Array.from({ length: 9 }, (_, i) => ({
  id: `edge-${i + 1}`,
  source: `node-${i + 1}`,
  target: `node-${i + 2}`,
  type: "smoothstep",
  animated: true,
}));
