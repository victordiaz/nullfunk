import type { LiveGenre, RadioStation } from './genres';

/**
 * Exact snake_case match to `RadioSnapshot` in `labs/audio-engine/src/engine/live.rs`,
 * so JSON snapshots serialized by the Rust engine (WASM or Android JNI) pass straight in.
 */
export interface RadioSnapshot {
  endless_mode: boolean;
  frequency_mhz: number;
  station_name: string;
  signal_strength: number;
  dj_log: string;
  current_genre: LiveGenre;
  current_key: string;
  energy: number;
  mutation_rate: number;
  radio_static: number;
  tape_wear: number;
  bar_counter: number;
  morph_bars_remaining: number;
  ambience: number;
  vinyl_overlay: number;
  night_overlay: number;
  overlay_density: number;
  active_overlay_count: number;
  mood_macro: number;
  space_macro: number;
  section_name: string;
  meter_l: number;
  meter_r: number;
  scope_wave: number[];
  /** Optional live BPM override if provided by host engine. */
  bpm?: number;
  /** Optional DSP macro readouts if provided by host engine. */
  reverb_mix?: number;
  delay_mix?: number;
  filter_cutoff?: number;
}

/** Physical controls on the NF-01 hardware device (all 0..1 unless noted). */
export interface RadioControls {
  /** Knob 0 "Tuner" — drives `frequency_mhz`. */
  tuner: number;
  /** Knob 1 "Band" — 3-position selector. */
  band: 0 | 1 | 2;
  /** Knob 2 "Sweep" — drives `energy`. */
  sweep: number;
  /** Knob 3 "Volume". */
  volume: number;
  /** Knob 4 "Gain Lvl" — meter / scope gain. */
  gain: number;
  /** Knob 5 "Balance" — L/R meter balance. */
  balance: number;
}

export type TimeOfDay = 'Dawn' | 'AshDay' | 'Dusk' | 'Midnight';
export type Weather = 'Clear' | 'AshRain' | 'DustWind' | 'IonosphereStorm';

/**
 * Wasteland world simulation state, matching `labs/radio-director/src/world.rs`.
 */
export interface WorldState {
  time_of_day: TimeOfDay;
  weather: Weather;
  /** Geomagnetic interference index (0..=9). */
  solar_kp: number;
  /** Solar trickle-charge battery percentage (15..=100). */
  battery_pct: number;
  /** Days since the airwaves died (e.g. 1482). */
  day: number;
  /** Optional simulated hour (0..=23) when synced from Rust `WorldState`. */
  hour?: number;
  /** Optional simulated minute (0..=59) when synced from Rust `WorldState`. */
  minute?: number;
}

export interface TransportState {
  playing: boolean;
  recording: boolean;
}

export type ModelPhase =
  | 'idle'
  | 'loading'
  | 'ready'
  | 'thinking'
  | 'generating'
  | 'applying'
  | 'fallback'
  | 'error';

export interface ModelActivity {
  phase: ModelPhase;
  backend: string; // e.g. 'LOCAL 0.8B', 'ON-DEVICE 0.8B', 'WASM OFFLINE'
  modelName: string; // e.g. 'Qwen3.5-0.8B Q4_K_M'
  detail: string; // e.g. 'Thinking: "salty green"...'
  startedAtMs?: number; // timestamp when current loading/thinking started
  lastLatencyMs?: number;
}

export const BAND_PAGES = ['STATION', 'SCOPE', 'MIX'] as const;
export type BandPage = (typeof BAND_PAGES)[number];

export const MINIMAL_LAYOUT_NAMES = ['Mono Deck', 'Mono Wave', 'Mono Scope', 'Mono Spectrum', 'Mono Dial', 'Mono Rings', 'Mono Type'] as const;
export const LAYOUT_NAMES = [...MINIMAL_LAYOUT_NAMES, 'Wireframe', 'OP-1 Rig', 'Spectrum', 'Topo Scan', 'Phosphor'] as const;
export type LayoutName = (typeof LAYOUT_NAMES)[number];

export const PALETTE_NAMES = [
  'Signal',
  'NF-01 Amber',
  'Phosphor Green',
  'Ice Telemetry',
  'VFD Cyan',
  'Alert Red',
  'Paper Mono',
] as const;
export type PaletteName = (typeof PALETTE_NAMES)[number];

export interface Palette {
  /** main lit segments */
  main: string;
  /** secondary / dimmer elements */
  dim: string;
  /** unlit segments (barely visible) */
  ghost: string;
  /** bright text */
  text: string;
  /** labels */
  label: string;
  /** two accent colours for traces & alerts */
  accentA: string;
  accentB: string;
}

export type MacroName =
  | 'energy'
  | 'radio_static'
  | 'tape_wear'
  | 'static'
  | 'tape'
  | 'rain'
  | 'reverb'
  | 'delay'
  | 'cutoff'
  | 'mood'
  | 'space';

/** Two-way commands emitted by `RadioStore` to notify a host engine (WASM AudioWorklet or Android JNI). */
export type RadioCommand =
  | { type: 'tune'; frequency_mhz: number }
  | { type: 'select_genre'; genre: LiveGenre; frequency_mhz: number }
  | { type: 'control'; key: keyof RadioControls; value: number }
  | { type: 'macro'; name: MacroName; value: number }
  | { type: 'transport'; action: 'play' | 'stop' | 'rec'; playing: boolean; recording: boolean }
  | { type: 'seek'; dir: 1 | -1; station: RadioStation }
  | { type: 'direct_prompt'; prompt: string };
