This is a [Next.js](https://nextjs.org) project bootstrapped with [`create-next-app`](https://nextjs.org/docs/app/api-reference/cli/create-next-app).

## Getting Started

**Important:** Before running the development server, you need to build the WebAssembly module:

```bash
pnpm run build:wasm
```

This compiles the Rust code in the `wasm/` directory and generates the necessary JavaScript bindings in the `pkg/` directory.

Then, run the development server:

```bash
npm run dev
# or
yarn dev
# or
pnpm dev
# or
bun dev
```

Open [http://localhost:3000](http://localhost:3000) with your browser to see the result.

You can start editing the page by modifying `app/page.tsx`. The page auto-updates as you edit the file.

This project uses [`next/font`](https://nextjs.org/docs/app/building-your-application/optimizing/fonts) to automatically optimize and load [Geist](https://vercel.com/font), a new font family for Vercel.

## Learn More

To learn more about Next.js, take a look at the following resources:

- [Next.js Documentation](https://nextjs.org/docs) - learn about Next.js features and API.
- [Learn Next.js](https://nextjs.org/learn) - an interactive Next.js tutorial.

You can check out [the Next.js GitHub repository](https://github.com/vercel/next.js) - your feedback and contributions are welcome!

## Deploy on Vercel

The easiest way to deploy your Next.js app is to use the [Vercel Platform](https://vercel.com/new?utm_medium=default-template&filter=next.js&utm_source=create-next-app&utm_campaign=create-next-app-readme) from the creators of Next.js.

Check out our [Next.js deployment documentation](https://nextjs.org/docs/app/building-your-application/deploying) for more details.

## WebAssembly Workflow

- The Rust crate in `wasm/` exposes the `two_sum` helper that the Next.js app imports at runtime.
- `pnpm run build:wasm` rebuilds the module using the Rust toolchain from `rustup`, generates the JS glue in `pkg/`, and copies the compiled `.wasm` into `public/pkg/`.
- `pnpm run test:wasm` runs the Rust unit tests through `wasm-pack test --node` so the code is exercised inside a Wasm runtime.
- Run the build script whenever you change files under `wasm/` so the frontend sees the latest WebAssembly artifacts.
- During local development, run the build script once before `pnpm dev`; the Next.js page will load the wasm bundle dynamically and render the demo result.
