"use client";

import { useCallback, useEffect, useRef } from "react";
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
import { Pane } from "tweakpane";

import { nodes as initialNodes, edges as initialEdges } from "@/config/flow";

function FlowCanvas() {
  const [nodes, setNodes, onNodesChange] = useNodesState(initialNodes);
  const [edges, setEdges, onEdgesChange] = useEdgesState(initialEdges);
  const paneContainerRef = useRef<HTMLDivElement>(null);
  const paneRef = useRef<Pane | null>(null);

  const onConnect = useCallback(
    (params: Connection) => setEdges((eds) => addEdge(params, eds)),
    [setEdges]
  );

  // Initialize Tweakpane
  useEffect(() => {
    if (!paneContainerRef.current) return;

    const pane = new Pane({
      container: paneContainerRef.current,
      title: "Controls",
    });

    // Add "sort it" button
    pane
      .addButton({
        title: "sort it",
      })
      .on("click", () => {
        // Placeholder handler
        console.log("Sort it clicked!");
      });

    paneRef.current = pane;

    // Cleanup on unmount
    return () => {
      pane.dispose();
    };
  }, []);

  return (
    <div className="w-full h-screen relative">
      {/* Tweakpane container - fixed at top-right */}
      <div ref={paneContainerRef} className="absolute top-4 right-4 z-10" />

      <ReactFlow
        nodes={nodes}
        edges={edges}
        onNodesChange={onNodesChange}
        onEdgesChange={onEdgesChange}
        onConnect={onConnect}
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
