"use client";
import {
  useEffect,
  useRef,
  type Dispatch,
  type FC,
  type SetStateAction,
} from "react";
import type { Edge } from "@xyflow/react";
import { Pane } from "tweakpane";

import {
  EDGE_TYPES,
  type EdgeType,
  LAYOUT_OPTIONS,
  type LayoutType,
} from "@/config/flow";

type DebugPaneProps = {
  onSort: (layoutType: LayoutType) => Promise<void> | void;
  edges: Edge[];
  setEdges: Dispatch<SetStateAction<Edge[]>>;
};

const EDGE_TYPE_OPTIONS: Record<EdgeType, EdgeType> = EDGE_TYPES.reduce(
  (acc, edgeType) => {
    acc[edgeType] = edgeType;
    return acc;
  },
  {} as Record<EdgeType, EdgeType>
);

const LAYOUT_TYPE_OPTIONS: Record<LayoutType, LayoutType> =
  LAYOUT_OPTIONS.reduce((acc, layout) => {
    acc[layout.id] = layout.id;
    return acc;
  }, {} as Record<LayoutType, LayoutType>);

type EdgeSettings = {
  edgeType: EdgeType;
  animated: boolean;
};

type LayoutSettings = {
  layoutType: LayoutType;
};

const DebugPane: FC<DebugPaneProps> = ({ onSort, edges, setEdges }) => {
  const paneContainerRef = useRef<HTMLDivElement>(null);
  const paneRef = useRef<Pane | null>(null);
  const edgeSettingsRef = useRef<EdgeSettings>({
    edgeType: EDGE_TYPES[0],
    animated: false,
  });
  const layoutSettingsRef = useRef<LayoutSettings>({
    layoutType: LAYOUT_OPTIONS[0].id,
  });

  useEffect(() => {
    if (!paneContainerRef.current) return;

    const pane = new Pane({
      container: paneContainerRef.current,
      title: "Controls",
    });

    paneRef.current = pane;

    const edgeSettings = edgeSettingsRef.current;

    const edgesFolder = pane.addFolder({
      title: "Edges",
    });

    const edgeTypeBinding = edgesFolder
      .addBinding(edgeSettings, "edgeType", {
        label: "Edge Type",
        options: EDGE_TYPE_OPTIONS,
      })
      .on("change", (event) => {
        const nextType = event.value as EdgeType;
        setEdges((currentEdges) =>
          currentEdges.map((edge) => ({
            ...edge,
            type: nextType,
          }))
        );
      });

    const animatedBinding = edgesFolder
      .addBinding(edgeSettings, "animated", {
        label: "Animated",
      })
      .on("change", (event) => {
        const nextAnimated = Boolean(event.value);
        setEdges((currentEdges) =>
          currentEdges.map((edge) => ({
            ...edge,
            animated: nextAnimated,
          }))
        );
      });

    const layoutFolder = pane.addFolder({
      title: "Layout",
    });

    const layoutSettings = layoutSettingsRef.current;

    const layoutTypeBinding = layoutFolder.addBinding(
      layoutSettings,
      "layoutType",
      {
        label: "Algorithm",
        options: LAYOUT_TYPE_OPTIONS,
      }
    );

    layoutFolder
      .addButton({
        title: "Apply Layout",
      })
      .on("click", async () => {
        try {
          await onSort(layoutSettings.layoutType);
        } catch (error) {
          console.error("Failed to apply layout", error);
        }
      });

    // Cleanup on unmount
    return () => {
      edgeTypeBinding.dispose();
      animatedBinding.dispose();
      layoutTypeBinding.dispose();
      pane.dispose();
      paneRef.current = null;
    };
  }, [onSort, setEdges]);

  useEffect(() => {
    const pane = paneRef.current;
    if (!pane) return;

    const edgeSettings = edgeSettingsRef.current;

    const firstEdgeType = edges[0]?.type ?? EDGE_TYPES[0];
    const normalizedType = EDGE_TYPES.includes(firstEdgeType as EdgeType)
      ? (firstEdgeType as EdgeType)
      : EDGE_TYPES[0];
    const animated =
      edges.length > 0 ? edges.every((edge) => edge.animated) : false;

    let needsRefresh = false;

    if (edgeSettings.edgeType !== normalizedType) {
      edgeSettings.edgeType = normalizedType;
      needsRefresh = true;
    }

    if (edgeSettings.animated !== animated) {
      edgeSettings.animated = animated;
      needsRefresh = true;
    }

    if (needsRefresh) {
      pane.refresh();
    }
  }, [edges]);

  return <div ref={paneContainerRef} className="absolute top-4 right-4 z-10" />;
};

export default DebugPane;
