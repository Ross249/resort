"use client";

import {
  useCallback,
  useEffect,
  useMemo,
  useRef,
  type ComponentProps,
} from "react";
import {
  ReactFlow,
  Background,
  Controls,
  MiniMap,
  useNodesState,
  useEdgesState,
  addEdge,
  Connection,
  ReactFlowProvider,
} from "@xyflow/react";
import "@xyflow/react/dist/style.css";

import {
  nodes as initialNodes,
  edgesLikeHierarchical as initialEdges,
  type LayoutType,
} from "@/config/flow";
import { runHierarchicalLayout } from "@/lib/layout";
import AnimatedNode from "./components/animated-node";
import DebugPane from "./components/debug-pane";

function FlowCanvas() {
  const [nodes, setNodes, onNodesChange] = useNodesState(initialNodes);
  const [edges, setEdges, onEdgesChange] = useEdgesState(initialEdges);
  const nodesRef = useRef(nodes);
  const edgesRef = useRef(edges);

  const nodeTypes = useMemo(
    () => ({
      animated: AnimatedNode,
    }),
    []
  );

  // Update refs in useEffect to avoid updating during render
  useEffect(() => {
    nodesRef.current = nodes;
    edgesRef.current = edges;
  }, [nodes, edges]);

  const onConnect = useCallback(
    (params: Connection) => setEdges((eds) => addEdge(params, eds)),
    [setEdges]
  );

  const handleSort = useCallback(
    async (layoutType: LayoutType) => {
      try {
        // TODO: Implement other layout algorithms (organic, circular, orthogonal)
        // Currently only hierarchical layout is implemented in WASM
        switch (layoutType) {
          case "hierarchical":
            const result = await runHierarchicalLayout({
              nodes: nodesRef.current,
              edges: edgesRef.current,
            });
            setNodes(result.nodes);
            break;
          case "organic":
          case "circular":
          case "orthogonal":
            // Fallback to hierarchical for now
            console.warn(
              `Layout type "${layoutType}" not yet implemented. Using hierarchical layout.`
            );
            const fallbackResult = await runHierarchicalLayout({
              nodes: nodesRef.current,
              edges: edgesRef.current,
            });
            setNodes(fallbackResult.nodes);
            break;
          default:
            console.error(`Unknown layout type: ${layoutType}`);
        }
      } catch (error) {
        console.error("Failed to run layout", error);
      }
    },
    [setNodes]
  );

  return (
    <div className="w-full h-screen relative">
      <DebugPane
        {...({
          onSort: handleSort,
          edges,
          setEdges,
        } satisfies ComponentProps<typeof DebugPane>)}
      />
      <ReactFlow
        nodes={nodes}
        edges={edges}
        onNodesChange={onNodesChange}
        onEdgesChange={onEdgesChange}
        onConnect={onConnect}
        nodeTypes={nodeTypes}
        fitView
        attributionPosition="bottom-left"
      >
        <Background />
        <Controls />
        <MiniMap />
      </ReactFlow>
    </div>
  );
}

export default function Home() {
  return (
    <ReactFlowProvider>
      <FlowCanvas />
    </ReactFlowProvider>
  );
}
