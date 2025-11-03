# Resort

A high-performance graph visualization and layout tool built with Next.js and Rust/WebAssembly. Resort combines the flexibility of React Flow with the computational power of Rust to deliver smooth, animated graph layouts with multiple layout algorithms, edge types, and real-time controls.

## Overview

Resort is a modern web application that visualizes directed graphs and applies sophisticated layout algorithms to organize nodes and edges. It features:

- **Smooth Animations**: Nodes and edges transition smoothly (300ms) when layouts are applied
- **High-Performance Layouts**: Four Rust-powered layout algorithms compiled to WebAssembly
  - **Hierarchical**: Layered layout emphasizing flow direction (source → sink)
  - **Organic**: Force-directed layout yielding natural clusters and symmetry
  - **Circular**: Concentric ring placement highlighting cyclical structures
  - **Orthogonal**: Grid-based compact layout with right-angle routing
- **Multiple Edge Types**: Support for 5 different edge rendering styles (default, straight, step, smoothstep, simplebezier)
- **Interactive Controls**: Real-time adjustment of layouts, edge types, and animations via Tweakpane UI
- **Custom Components**: Animated node and edge components built with Framer Motion

## Tech Stack

### Frontend

- **[Next.js 16](https://nextjs.org/)** - React framework with App Router
- **[React Flow](https://reactflow.dev/)** - Graph visualization library
- **[Framer Motion](https://www.framer.com/motion/)** - Animation library
- **[Tweakpane](https://tweakpane.github.io/docs/)** - Compact UI controls
- **[Tailwind CSS](https://tailwindcss.com/)** - Utility-first CSS framework
- **TypeScript** - Type-safe JavaScript

### Computational Library

- **[Rust](https://www.rust-lang.org/)** - Systems programming language
- **[wasm-pack](https://rustwasm.github.io/wasm-pack/)** - Rust to WebAssembly compiler
- **[wasm-bindgen](https://rustwasm.github.io/wasm-bindgen/)** - JavaScript/WebAssembly interop

## Layout Algorithms

Four distinct algorithms optimized for different graph structures:

### Hierarchical

Layered layout emphasizing flow direction (source → sink). Uses topological sorting to assign nodes to layers, minimizes edge crossings, and handles complex structures with multiple parents.

**Best for**: Workflows, data pipelines, supply chains, network flows

### Organic

Force-directed layout using simulated physical forces. Connected nodes attract, disconnected nodes repel, revealing natural clustering patterns and symmetry.

**Best for**: Social networks, knowledge graphs, biological networks

### Circular

Arranges connected components on concentric circles with even angular distribution. Highlights cyclical structures and maintains symmetry.

**Best for**: State machines, cyclic dependencies, periodic processes

### Orthogonal

Grid-based placement ordered by connectivity. Produces compact, structured layouts with minimal area.

**Best for**: Circuit diagrams, organizational charts, database schemas

_Reference: [yWorks Graph Layout](https://www.yworks.com/pages/interactive-showcase-of-graph-layouts#layout-algorithms)_

## Getting Started

### Prerequisites

- [Node.js](https://nodejs.org/) 18+ or compatible runtime (Bun, pnpm, etc.)
- [Rust](https://www.rust-lang.org/tools/install) toolchain with `cargo`
- [wasm-pack](https://rustwasm.github.io/wasm-pack/installer/)

### Installation

```bash
# Clone and install
git clone <repository-url>
cd resort
npm install

# Build WASM module (required before first run)
npm run build:wasm

# Start development server
npm run dev
```

Open [http://localhost:3000](http://localhost:3000)

## Project Structure

```
resort/
├── app/                          # Next.js App Router
│   ├── components/
│   │   ├── animated-node.tsx     # Custom animated node component
│   │   └── debug-pane.tsx        # Tweakpane controls UI
│   ├── layout.tsx                # Root layout
│   ├── page.tsx                  # Main graph canvas
│   └── globals.css               # Global styles
├── config/
│   └── flow.ts                   # Graph data, node/edge configs, constants
├── lib/
│   └── layout.ts                 # TypeScript interface to WASM module
├── wasm/                         # Rust/WebAssembly crate
│   ├── src/
│   │   ├── layout/
│   │   │   ├── hierarchical.rs   # Hierarchical layout algorithm
│   │   │   ├── organic.rs        # Organic (force-directed) layout
│   │   │   ├── circular.rs       # Circular layout algorithm
│   │   │   ├── orthogonal.rs     # Orthogonal (grid-based) layout
│   │   │   ├── types.rs          # Rust data structures
│   │   │   └── mod.rs            # Layout module exports
│   │   └── lib.rs                # WASM entry point & bindings
│   └── Cargo.toml                # Rust dependencies
├── pkg/                          # Generated WASM artifacts (git-ignored)
│   ├── wasm.js                   # JavaScript bindings
│   ├── wasm.d.ts                 # TypeScript definitions
│   └── wasm_bg.wasm              # Compiled WebAssembly binary
├── public/
│   └── pkg/                      # Public WASM assets for Next.js
└── package.json                  # Node.js dependencies & scripts
```

## Development

**Rust/WASM**: After modifying `wasm/`, rebuild with `npm run build:wasm` (compiles to WebAssembly, generates bindings). Test with `npm run test:wasm`.

**TypeScript/React**: Hot module reloading via `npm run dev` - no rebuild needed.

### Algorithm Implementation

Each algorithm (`wasm/src/layout/*.rs`) includes comprehensive unit tests and follows a consistent pattern:

1. Build adjacency graph from edges
2. Apply algorithm-specific ordering/placement logic
3. Calculate positions with configured spacing
4. Center layout within canvas bounds

**Configuration** (`config/flow.ts`): `canvasWidth`, `canvasHeight`, `horizontalSpacing`, `verticalSpacing`, `defaultNodeWidth`, `defaultNodeHeight`

## Scripts

- `npm run dev` - Start development server
- `npm run build` - Build production bundle
- `npm run build:wasm` - Compile Rust to WebAssembly
- `npm run test:wasm` - Run Rust unit tests

## Performance

**Complexity**: Hierarchical/Circular/Orthogonal: O(V + E), Organic: O(V² × I)  
**Typical**: 10-node graph computes in < 5ms  
**Features**: Async loading, zero-cost abstractions, no UI blocking

## Customization

**New Layouts**: Implement in `wasm/src/layout/<name>.rs`, export in `mod.rs` and `lib.rs`, rebuild WASM, add wrapper in `lib/layout.ts`, update UI controls.

**Animations**: Adjust duration/easing in `app/components/animated-node.tsx` (Framer Motion).

**Graph Data**: Edit `config/flow.ts` for nodes, edges, canvas dimensions, and layout-specific edge configurations.
