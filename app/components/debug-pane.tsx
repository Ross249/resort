"use client";
import { useEffect, useRef } from "react";
import { Pane } from "tweakpane";

type DebugPaneProps = {
  onSort: () => Promise<void> | void;
};

function DebugPane({ onSort }: DebugPaneProps) {
  const paneContainerRef = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!paneContainerRef.current) return;

    const pane = new Pane({
      container: paneContainerRef.current,
      title: "Controls",
    });

    pane
      .addButton({
        title: "sort it",
      })
      .on("click", async () => {
        try {
          await onSort();
        } catch (error) {
          console.error("Failed to sort graph", error);
        }
      });

    // Cleanup on unmount
    return () => {
      pane.dispose();
    };
  }, [onSort]);
  return <div ref={paneContainerRef} className="absolute top-4 right-4 z-10" />;
}

export default DebugPane;
