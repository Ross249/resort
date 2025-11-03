"use client";

import { Handle, Position, type Node, type NodeProps } from "@xyflow/react";
import { motion } from "motion/react";
import type { CSSProperties } from "react";

type AnimatedNodeData = {
  label?: string;
};

type AnimatedFlowNode = Node<AnimatedNodeData, "animated">;

type AnimatedNodeProps = NodeProps<AnimatedFlowNode> & {
  style?: CSSProperties;
};

const AnimatedNode = ({
  id,
  data,
  selected,
  dragging,
  style,
}: AnimatedNodeProps) => {
  const baseClassName =
    "flex h-full w-full flex-col items-center justify-center rounded-lg border border-slate-300 bg-white px-4 py-2 text-sm font-medium text-slate-900 shadow-sm transition-shadow";

  const selectedClassName = selected
    ? " ring-2 ring-slate-500 ring-offset-2"
    : "";
  const draggingClassName = dragging ? " shadow-lg" : "";

  return (
    <motion.div
      layout
      layoutId={id}
      initial={false}
      transition={{ duration: 0.3, ease: "easeInOut" }}
      style={style}
      className={`${baseClassName}${selectedClassName}${draggingClassName}`}
      data-testid="animated-node"
    >
      <Handle type="target" position={Position.Top} style={{ opacity: 0 }} />
      <div>{data?.label ?? id}</div>
      <Handle type="source" position={Position.Bottom} style={{ opacity: 0 }} />
    </motion.div>
  );
};

export default AnimatedNode;
