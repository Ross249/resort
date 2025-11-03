import type { Edge, Node } from "@xyflow/react";
import { DEFAULT_LAYOUT_CONFIG, NODE_HEIGHT, NODE_WIDTH } from "@/config/flow";

type WasmModule = typeof import("@/pkg/wasm");

export interface GraphNodePayload {
  id: string;
  width: number;
  height: number;
  position?: {
    x: number;
    y: number;
  };
}

export interface GraphEdgePayload {
  source: string;
  target: string;
}

export interface LayoutConfigPayload {
  canvasWidth: number;
  canvasHeight: number;
  horizontalSpacing: number;
  verticalSpacing: number;
  defaultNodeWidth: number;
  defaultNodeHeight: number;
}

export interface PositionedNodePayload {
  id: string;
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface LayoutResultPayload {
  nodes: PositionedNodePayload[];
}

export const HIERARCHICAL_LAYOUT_CONFIG: LayoutConfigPayload = {
  ...DEFAULT_LAYOUT_CONFIG,
};

let wasmModulePromise: Promise<WasmModule> | null = null;

async function getWasmModule(): Promise<WasmModule> {
  if (typeof window === "undefined") {
    throw new Error("WASM layout functions are only available in the browser");
  }

  if (!wasmModulePromise) {
    wasmModulePromise = import("@/pkg/wasm").then(async (module) => {
      await module.default();
      return module;
    });
  }

  return wasmModulePromise;
}

function resolveDimension(value: unknown, fallback: number): number {
  return typeof value === "number" && Number.isFinite(value) ? value : fallback;
}

function toGraphNodePayload(
  node: Node,
  config: LayoutConfigPayload
): GraphNodePayload {
  const width = resolveDimension(
    (node.width as number | undefined) ??
      (typeof node.style?.width === "number" ? node.style.width : undefined),
    config.defaultNodeWidth ?? NODE_WIDTH
  );
  const height = resolveDimension(
    (node.height as number | undefined) ??
      (typeof node.style?.height === "number" ? node.style.height : undefined),
    config.defaultNodeHeight ?? NODE_HEIGHT
  );

  return {
    id: node.id,
    width,
    height,
    position: node.position
      ? {
          x: node.position.x,
          y: node.position.y,
        }
      : undefined,
  };
}

function toGraphEdgePayload(edge: Edge): GraphEdgePayload {
  return {
    source: edge.source,
    target: edge.target,
  };
}

function applyLayoutToNodes(
  nodes: Node[],
  layout: LayoutResultPayload
): Node[] {
  const layoutMap = new Map(layout.nodes.map((entry) => [entry.id, entry]));

  return nodes.map((node) => {
    const positioned = layoutMap.get(node.id);
    if (!positioned) {
      return node;
    }

    const style = {
      ...node.style,
      width: positioned.width,
      height: positioned.height,
    };

    return {
      ...node,
      position: { x: positioned.x, y: positioned.y },
      width: positioned.width,
      height: positioned.height,
      style,
    };
  });
}

export async function runHierarchicalLayout({
  nodes,
  edges,
  config = HIERARCHICAL_LAYOUT_CONFIG,
}: {
  nodes: Node[];
  edges: Edge[];
  config?: LayoutConfigPayload;
}): Promise<{ nodes: Node[] }> {
  const wasm = await getWasmModule();
  const nodePayload = nodes.map((node) => toGraphNodePayload(node, config));
  const edgePayload = edges.map(toGraphEdgePayload);
  const layoutResult = (await wasm.compute_hierarchical_layout(
    nodePayload,
    edgePayload,
    config
  )) as unknown as LayoutResultPayload;

  return {
    nodes: applyLayoutToNodes(nodes, layoutResult),
  };
}

export async function runOrganicLayout({
  nodes,
  edges,
  config = HIERARCHICAL_LAYOUT_CONFIG,
}: {
  nodes: Node[];
  edges: Edge[];
  config?: LayoutConfigPayload;
}): Promise<{ nodes: Node[] }> {
  const wasm = await getWasmModule();
  const nodePayload = nodes.map((node) => toGraphNodePayload(node, config));
  const edgePayload = edges.map(toGraphEdgePayload);
  const layoutResult = (await wasm.compute_organic_layout(
    nodePayload,
    edgePayload,
    config
  )) as unknown as LayoutResultPayload;

  return {
    nodes: applyLayoutToNodes(nodes, layoutResult),
  };
}

export async function runCircularLayout({
  nodes,
  edges,
  config = HIERARCHICAL_LAYOUT_CONFIG,
}: {
  nodes: Node[];
  edges: Edge[];
  config?: LayoutConfigPayload;
}): Promise<{ nodes: Node[] }> {
  const wasm = await getWasmModule();
  const nodePayload = nodes.map((node) => toGraphNodePayload(node, config));
  const edgePayload = edges.map(toGraphEdgePayload);
  const layoutResult = (await wasm.compute_circular_layout(
    nodePayload,
    edgePayload,
    config
  )) as unknown as LayoutResultPayload;

  return {
    nodes: applyLayoutToNodes(nodes, layoutResult),
  };
}

export async function runOrthogonalLayout({
  nodes,
  edges,
  config = HIERARCHICAL_LAYOUT_CONFIG,
}: {
  nodes: Node[];
  edges: Edge[];
  config?: LayoutConfigPayload;
}): Promise<{ nodes: Node[] }> {
  const wasm = await getWasmModule();
  const nodePayload = nodes.map((node) => toGraphNodePayload(node, config));
  const edgePayload = edges.map(toGraphEdgePayload);
  const layoutResult = (await wasm.compute_orthogonal_layout(
    nodePayload,
    edgePayload,
    config
  )) as unknown as LayoutResultPayload;

  return {
    nodes: applyLayoutToNodes(nodes, layoutResult),
  };
}
