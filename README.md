# Resort

A high-performance graph visualization and layout tool built with Next.js and Rust/WebAssembly. Resort combines the flexibility of React Flow with the computational power of Rust to deliver smooth, animated graph layouts with multiple edge types and real-time controls.

## Overview

Resort is a modern web application that visualizes directed graphs and applies sophisticated layout algorithms to organize nodes and edges. It features:

- **Smooth Animations**: Nodes and edges transition smoothly (300ms) when layouts are applied
- **High-Performance Layouts**: Rust-powered hierarchical layout algorithm compiled to WebAssembly
- **Multiple Edge Types**: Support for 5 different edge rendering styles (default, straight, step, smoothstep, simplebezier)
- **Interactive Controls**: Real-time adjustment of edge types and animations via Tweakpane UI
- **Custom Components**: Animated node and edge components built with Framer Motion

## Tech Stack

### Frontend

- **[Next.js 16](https://nextjs.org/)** - React framework with App Router
- **[React Flow](https://reactflow.dev/)** - Graph visualization library
- **[Framer Motion](https://www.framer.com/motion/)** - Animation library
- **[Tweakpane](https://tweakpane.github.io/docs/)** - Compact UI controls
- **[Tailwind CSS](https://tailwindcss.com/)** - Utility-first CSS framework
- **TypeScript** - Type-safe JavaScript

### Backend

- **[Rust](https://www.rust-lang.org/)** - Systems programming language
- **[wasm-pack](https://rustwasm.github.io/wasm-pack/)** - Rust to WebAssembly compiler
- **[wasm-bindgen](https://rustwasm.github.io/wasm-bindgen/)** - JavaScript/WebAssembly interop

## Features

### Animated Nodes

Custom node components that smoothly transition to new positions when layouts are applied. Built with Framer Motion for fluid animations.

### Animated Edges

Edges smoothly reposition themselves following node movements, maintaining visual continuity during layout changes.

### Hierarchical Layout vs Tree Layout

Resort implements a **hierarchical layout** algorithm, which is distinct from a tree layout:

#### Hierarchical Layout (Current Implementation)

- **Designed for directed graphs** with a main flow direction (top-to-bottom or left-to-right)
- **Handles complex structures**: Supports nodes with multiple parents, cross-layer connections, and cycles
- **Use cases**: Workflows, BPMN diagrams, supply chains, data pipelines, network flows
- **Features**:
  - Assigns nodes to layers based on edge dependencies (topological sorting)
  - Minimizes edge crossings between layers
  - Centers the entire graph within the canvas
  - Handles disconnected components gracefully
  - Supports configurable spacing between layers and nodes

#### Tree Layout (Alternative)

- **Designed for tree structures only**: Each node has exactly one parent (except root)
- **No cycles or cross-edges**: Pure hierarchical parent-child relationships
- **Use cases**: Organization charts, file systems, family trees, taxonomies
- **Constraints**: Cannot handle graphs with multiple parents or back-edges

**Reference**: See [yFiles Hierarchical Layout](https://www.yfiles.com/the-yfiles-sdk/features/automatic-layouts/hierarchical-layout) for industry-standard hierarchical layout concepts.

### Interactive Controls

Debug pane with real-time controls for:

- **Edge Type**: Switch between default (bezier), straight, step, smoothstep, and simplebezier
- **Animated**: Toggle edge animation markers on/off
- **Apply Sort**: Trigger hierarchical layout recalculation

## Getting Started

### Prerequisites

- [Node.js](https://nodejs.org/) 18+ or compatible runtime (Bun, pnpm, etc.)
- [Rust](https://www.rust-lang.org/tools/install) toolchain with `cargo`
- [wasm-pack](https://rustwasm.github.io/wasm-pack/installer/)

### Installation

1. **Clone the repository**

   ```bash
   git clone <repository-url>
   cd resort
   ```

2. **Install dependencies**

   ```bash
   npm install
   # or
   pnpm install
   # or
   yarn install
   ```

3. **Build the WebAssembly module** (Required before first run)

   ```bash
   npm run build:wasm
   # or
   pnpm run build:wasm
   ```

   This compiles the Rust code in `wasm/` and generates JavaScript bindings in `pkg/`.

4. **Run the development server**

   ```bash
   npm run dev
   # or
   pnpm dev
   ```

5. **Open your browser**
   Navigate to [http://localhost:3000](http://localhost:3000)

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
│   │   │   ├── types.rs          # Rust data structures
│   │   │   └── mod.rs            # Layout module exports
│   │   └── lib.rs                # WASM entry point
│   └── Cargo.toml                # Rust dependencies
├── pkg/                          # Generated WASM artifacts (git-ignored)
│   ├── wasm.js                   # JavaScript bindings
│   ├── wasm.d.ts                 # TypeScript definitions
│   └── wasm_bg.wasm              # Compiled WebAssembly binary
├── public/
│   └── pkg/                      # Public WASM assets for Next.js
└── package.json                  # Node.js dependencies & scripts
```

## Development Workflow

### Working with Rust/WASM

When you modify Rust code in `wasm/`:

1. **Rebuild the WASM module**

   ```bash
   npm run build:wasm
   ```

   This:

   - Compiles Rust to WebAssembly using `wasm-pack`
   - Generates JS bindings in `pkg/`
   - Copies `.wasm` file to `public/pkg/` for Next.js static serving

2. **Run tests**
   ```bash
   npm run test:wasm
   ```
   Executes Rust unit tests in a WebAssembly runtime via `wasm-pack test --node`.

### Working with TypeScript/React

The Next.js dev server (`npm run dev`) provides hot module reloading for TypeScript and React changes. No rebuild needed.

### Layout Algorithm Details

The hierarchical layout algorithm (`wasm/src/layout/hierarchical.rs`) implements the core principles of hierarchical graph drawing:

#### Algorithm Steps

1. **Layer Assignment (Layering)**: Uses topological sorting to assign nodes to layers based on edge dependencies, establishing the main flow direction
2. **Node Sequencing**: Orders nodes within each layer to minimize edge crossings
3. **Coordinate Assignment**: Calculates actual positions for nodes and determines edge routing
4. **Centering**: Balances the entire graph within the canvas for optimal visibility

#### Key Characteristics

- **Directed Graph Support**: Handles any directed graph, not just trees
- **Flow Direction**: Currently implements top-to-bottom layout (can be extended to left-to-right)
- **Edge Crossing Minimization**: Reduces visual complexity by ordering nodes intelligently
- **Disconnected Component Handling**: Manages graphs with multiple roots or isolated subgraphs

#### Configuration Options

Available in `config/flow.ts`:

- `canvasWidth` / `canvasHeight`: Target canvas dimensions
- `horizontalSpacing`: Gap between nodes in the same layer
- `verticalSpacing`: Gap between layers
- `defaultNodeWidth` / `defaultNodeHeight`: Fallback dimensions

**Based on**: Industry-standard hierarchical layout algorithms as described in [yFiles documentation](https://www.yfiles.com/the-yfiles-sdk/features/automatic-layouts/hierarchical-layout).

## Scripts

| Command              | Description                                        |
| -------------------- | -------------------------------------------------- |
| `npm run dev`        | Start Next.js development server with hot reload   |
| `npm run build`      | Build Next.js production bundle                    |
| `npm run start`      | Serve production build                             |
| `npm run lint`       | Run ESLint                                         |
| `npm run build:wasm` | Compile Rust to WebAssembly + generate JS bindings |
| `npm run test:wasm`  | Run Rust unit tests in WASM runtime                |

## Browser Support

Requires a modern browser with:

- WebAssembly support (all major browsers since 2017)
- ES2020+ JavaScript features
- CSS custom properties and transitions

## Performance

The Rust/WASM layout engine provides:

- **Predictable performance**: O(V + E) complexity for hierarchical layout
- **No blocking**: Async WASM module loading
- **Memory efficiency**: Rust's zero-cost abstractions

Graph with 10 nodes and 11 edges typically computes in < 1ms.

## Customization

### Adding New Layout Algorithms

1. Implement algorithm in `wasm/src/layout/<algorithm>.rs`
2. Export function in `wasm/src/lib.rs` via `#[wasm_bindgen]`
3. Add TypeScript interface in `lib/layout.ts`
4. Call from `app/page.tsx`

### Customizing Animations

Animation duration and easing can be adjusted in:

- **Nodes**: `app/components/animated-node.tsx` (Framer Motion config)
- **Edges**: CSS transitions in edge component (if implemented)

### Modifying Graph Data

Edit `config/flow.ts` to change:

- Initial node positions and data
- Edge connections and types
- Canvas dimensions and spacing

## Learn More

- [React Flow Documentation](https://reactflow.dev/learn)
- [Next.js Documentation](https://nextjs.org/docs)
- [Rust and WebAssembly](https://rustwasm.github.io/book/)
- [wasm-pack Documentation](https://rustwasm.github.io/wasm-pack/)
- [Framer Motion API](https://www.framer.com/motion/)

## License

[Add your license here]
