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

### Hierarchical Layout

A Rust-implemented topological sort algorithm that:

- Assigns nodes to hierarchical layers based on dependencies
- Centers layers within the canvas for optimal visibility
- Handles disconnected components gracefully
- Distributes nodes within layers with configurable spacing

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

The hierarchical layout algorithm (`wasm/src/layout/hierarchical.rs`) performs:

1. **Topological Sort**: Orders nodes based on edge dependencies
2. **Layer Assignment**: Places nodes in horizontal layers by depth
3. **Layer Balancing**: Centers the entire graph vertically within canvas
4. **Horizontal Distribution**: Spaces nodes within each layer

Configuration options in `config/flow.ts`:

- `canvasWidth` / `canvasHeight`: Target canvas dimensions
- `horizontalSpacing`: Gap between nodes in the same layer
- `verticalSpacing`: Gap between layers
- `defaultNodeWidth` / `defaultNodeHeight`: Fallback dimensions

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
