"use client";

import { useEffect, useState } from "react";

export default function Home() {
  const [twoSumResult, setTwoSumResult] = useState<string>("");

  useEffect(() => {
    async function loadWasm() {
      try {
        const wasm = await import("@/pkg/wasm");
        await wasm.default();
        const nums = [2, 7, 11, 15];
        const target = 9;
        const result = wasm.two_sum(new Int32Array(nums), target);
        setTwoSumResult(
          `Two Sum([${nums.join(", ")}], ${target}) = [${Array.from(
            result
          ).join(", ")}]`
        );
      } catch (error) {
        setTwoSumResult(`Error: ${error}`);
      }
    }
    loadWasm();
  }, []);

  return (
    <div className="flex min-h-screen items-center justify-center bg-zinc-50 font-sans dark:bg-black">
      <main className="flex min-h-screen w-full max-w-3xl flex-col items-center justify-between py-32 px-16 bg-white dark:bg-black sm:items-start">
        <div className="flex flex-col items-center gap-6 text-center sm:items-start sm:text-left">
          <h1 className="max-w-xs text-3xl font-semibold leading-10 tracking-tight text-black dark:text-zinc-50">
            WebAssembly Two Sum Demo
          </h1>
          {twoSumResult && (
            <div className="rounded-lg bg-zinc-100 dark:bg-zinc-900 p-4 font-mono text-sm">
              {twoSumResult}
            </div>
          )}
        </div>
      </main>
    </div>
  );
}
