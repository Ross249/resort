"use client";
import { useEffect, useRef } from "react";
import { Pane } from "tweakpane";

const DebugPane = () => {
  const paneContainerRef = useRef<HTMLDivElement>(null);
  const paneRef = useRef<Pane | null>(null);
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
  return <div ref={paneContainerRef} className="absolute top-4 right-4 z-10" />;
};

export default DebugPane;
