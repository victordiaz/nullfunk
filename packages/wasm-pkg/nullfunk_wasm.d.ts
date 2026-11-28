/* tslint:disable */
/* eslint-disable */
export class NullfunkWasm {
  free(): void;
  /**
   * Advance the wasteland simulation clock by `minutes` (in 40-minute world ticks, minimum 1 tick
   * when `minutes > 0`) and apply subtle atmospheric modulation to the live engine.
   */
  tick_world(minutes: number): string;
  /**
   * Return JSON array of all 28 canonical genre metadata objects:
   * `{ slug, name, frequency_mhz, default_key, default_bpm }`.
   */
  list_genres(): string;
  set_playing(playing: boolean): void;
  get_snapshot(): string;
  /**
   * Zero-allocation hot path: fills interleaved stereo PCM (`[L0, R0, L1, R1, ...]`).
   */
  render_stereo(out: Float32Array): void;
  /**
   * Generate a deterministic offline directive via `nullfunk-radio-director`, apply it to the
   * live audio engine, sync wasteland atmospheric macros, and return JSON `{ directive, snapshot, world }`.
   */
  direct_offline(prompt: string): string;
  apply_directive(json: string): string;
  get_world_state(): string;
  /**
   * Build the canonical v2 `(system, user)` prompt pair for WebLLM / local SLM inference.
   */
  build_llm_prompt(prompt: string): string;
  constructor(sample_rate: number, seed: number);
  tune(freq_mhz: number): string;
  load_sf2(bytes: Uint8Array): void;
  load_wav(name: string, bytes: Uint8Array): string;
  set_genre(genre: string): string;
  set_macro(name: string, value: number): void;
}

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
  readonly memory: WebAssembly.Memory;
  readonly __wbg_nullfunkwasm_free: (a: number, b: number) => void;
  readonly nullfunkwasm_apply_directive: (a: number, b: number, c: number) => [number, number, number, number];
  readonly nullfunkwasm_build_llm_prompt: (a: number, b: number, c: number) => [number, number];
  readonly nullfunkwasm_direct_offline: (a: number, b: number, c: number) => [number, number];
  readonly nullfunkwasm_get_snapshot: (a: number) => [number, number];
  readonly nullfunkwasm_get_world_state: (a: number) => [number, number];
  readonly nullfunkwasm_list_genres: (a: number) => [number, number];
  readonly nullfunkwasm_load_sf2: (a: number, b: number, c: number) => [number, number];
  readonly nullfunkwasm_load_wav: (a: number, b: number, c: number, d: number, e: number) => [number, number, number, number];
  readonly nullfunkwasm_new: (a: number, b: number) => number;
  readonly nullfunkwasm_render_stereo: (a: number, b: number, c: number, d: any) => void;
  readonly nullfunkwasm_set_genre: (a: number, b: number, c: number) => [number, number, number, number];
  readonly nullfunkwasm_set_macro: (a: number, b: number, c: number, d: number) => void;
  readonly nullfunkwasm_set_playing: (a: number, b: number) => void;
  readonly nullfunkwasm_tick_world: (a: number, b: number) => [number, number];
  readonly nullfunkwasm_tune: (a: number, b: number) => [number, number];
  readonly __wbindgen_export_0: WebAssembly.Table;
  readonly __wbindgen_free: (a: number, b: number, c: number) => void;
  readonly __wbindgen_malloc: (a: number, b: number) => number;
  readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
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
