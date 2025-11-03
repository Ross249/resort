/* tslint:disable */
/* eslint-disable */
/**
 * Compute a hierarchical layout inspired by yWorks' layered algorithm showcase.
 *
 * Accepts JSON-serialisable node/edge/config payloads, produces new positions for nodes.
 */
export function compute_hierarchical_layout(nodes: any, edges: any, config: any): any;
/**
 * Compute an organic (force-directed) layout for graphs with natural clustering.
 */
export function compute_organic_layout(nodes: any, edges: any, config: any): any;
/**
 * Compute a circular layout that groups connected components into concentric rings.
 */
export function compute_circular_layout(nodes: any, edges: any, config: any): any;
/**
 * Compute an orthogonal layout that aligns nodes on a grid with compact spacing.
 */
export function compute_orthogonal_layout(nodes: any, edges: any, config: any): any;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
  readonly memory: WebAssembly.Memory;
  readonly compute_hierarchical_layout: (a: any, b: any, c: any) => [number, number, number];
  readonly compute_organic_layout: (a: any, b: any, c: any) => [number, number, number];
  readonly compute_circular_layout: (a: any, b: any, c: any) => [number, number, number];
  readonly compute_orthogonal_layout: (a: any, b: any, c: any) => [number, number, number];
  readonly __wbindgen_malloc: (a: number, b: number) => number;
  readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
  readonly __wbindgen_exn_store: (a: number) => void;
  readonly __externref_table_alloc: () => number;
  readonly __wbindgen_externrefs: WebAssembly.Table;
  readonly __externref_table_dealloc: (a: number) => void;
  readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;
/**
* Instantiates the given `module`, which can either be bytes or
* a precompiled `WebAssembly.Module`.
*
* @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
*
* @returns {InitOutput}
*/
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
* If `module_or_path` is {RequestInfo} or {URL}, makes a request and
* for everything else, calls `WebAssembly.instantiate` directly.
*
* @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
*
* @returns {Promise<InitOutput>}
*/
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
