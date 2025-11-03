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
  type Edge,
} from "@xyflow/react";
import "@xyflow/react/dist/style.css";

import {
  nodes as initialNodes,
  getEdgesForLayout,
  type LayoutType,
} from "@/config/flow";
import {
  runHierarchicalLayout,
  runOrganicLayout,
  runCircularLayout,
} from "@/lib/layout";
import AnimatedNode from "./components/animated-node";
import DebugPane from "./components/debug-pane";

function FlowCanvas() {
  const initialEdges = useMemo(() => getEdgesForLayout("hierarchical"), []);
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
        const {
          edgeType: currentEdgeType,
          dataEdgeType,
          animated: currentAnimated,
        } = ((): {
          edgeType: string | undefined;
          dataEdgeType: string | undefined;
          animated: boolean;
        } => {
          const firstEdge = edgesRef.current[0];
          if (!firstEdge) {
            return {
              edgeType: undefined,
              dataEdgeType: undefined,
              animated: false,
            };
          }

          const edgeType =
            typeof firstEdge.type === "string" ? firstEdge.type : undefined;
          const dataEdgeType =
            typeof firstEdge.data?.edgeType === "string"
              ? (firstEdge.data.edgeType as string)
              : undefined;

          return {
            edgeType,
            dataEdgeType,
            animated: Boolean(firstEdge.animated),
          };
        })();

        const nextEdges = getEdgesForLayout(layoutType).map((edge) => {
          const fallbackType =
            typeof edge.type === "string" ? edge.type : "default";
          const resolvedType = currentEdgeType ?? dataEdgeType ?? fallbackType;

          return {
            ...edge,
            type: resolvedType,
            data: {
              ...(edge.data ?? {}),
              edgeType: resolvedType,
            },
            animated: currentAnimated,
          } as Edge;
        });
        setEdges(nextEdges);
        edgesRef.current = nextEdges;

        const layoutResult = await (async () => {
          switch (layoutType) {
            case "hierarchical":
              return runHierarchicalLayout({
                nodes: nodesRef.current,
                edges: nextEdges,
              });
            case "organic":
              return runOrganicLayout({
                nodes: nodesRef.current,
                edges: nextEdges,
              });
            case "circular":
              return runCircularLayout({
                nodes: nodesRef.current,
                edges: nextEdges,
              });
            case "orthogonal":
              console.warn(
                `Layout type "${layoutType}" not yet implemented. Using hierarchical layout.`
              );
              return runHierarchicalLayout({
                nodes: nodesRef.current,
                edges: nextEdges,
              });
            default:
              throw new Error(`Unknown layout type: ${layoutType}`);
          }
        })();

        nodesRef.current = layoutResult.nodes;
        setNodes(layoutResult.nodes);
      } catch (error) {
        console.error("Failed to run layout", error);
      }
    },
    [setEdges, setNodes]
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
