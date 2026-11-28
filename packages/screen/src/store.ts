import {
  FM_MAX,
  FM_MIN,
  GENRE_BPM,
  type LiveGenre,
  seekStation,
  stationForFrequency,
  stationForGenre,
} from './genres';
import type {
  LayoutName,
  MacroName,
  ModelActivity,
  ModelPhase,
  PaletteName,
  RadioCommand,
  RadioControls,
  RadioSnapshot,
  TransportState,
  WorldState,
} from './types';

type Listener = () => void;
type CommandListener = (cmd: RadioCommand) => void;

const SECTIONS = ['INTRO', 'GROOVE', 'BUILD', 'DROP', 'BREAKDOWN', 'OUTRO'] as const;
const SCOPE_LEN = 256;

const ACTIVE_MODEL_PHASES = new Set<ModelPhase>(['loading', 'thinking', 'generating', 'applying']);

export function createDefaultWorldState(): WorldState {
  return {
    time_of_day: 'Midnight',
    weather: 'AshRain',
    solar_kp: 4,
    battery_pct: 74,
    day: 1482,
    hour: 2,
    minute: 40,
  };
}

export function createDefaultModelActivity(): ModelActivity {
  return {
    phase: 'ready',
    backend: 'OFFLINE BRAIN',
    modelName: 'radio-director',
    detail: 'Standby — ready for transmission',
  };
}

function initialSnapshot(mhz: number): RadioSnapshot {
  const { station, signal } = stationForFrequency(mhz);
  return {
    endless_mode: true,
    frequency_mhz: mhz,
    station_name: station.name,
    signal_strength: signal,
    dj_log: `Locked on ${station.name} · ${station.default_key}`,
    current_genre: station.genre,
    current_key: station.default_key,
    energy: 0.62,
    mutation_rate: 0.35,
    radio_static: Math.max(0.06, 1 - signal),
    tape_wear: 0.22,
    bar_counter: 0,
    morph_bars_remaining: 0,
    ambience: 0.32,
    vinyl_overlay: 0.14,
    night_overlay: 0.45,
    overlay_density: 0.3,
    active_overlay_count: 2,
    mood_macro: 0.5,
    space_macro: 0.4,
    section_name: SECTIONS[0],
    meter_l: 0,
    meter_r: 0,
    scope_wave: new Array<number>(SCOPE_LEN).fill(0),
    bpm: station.default_bpm,
    reverb_mix: 0.34,
    delay_mix: 0.32,
    filter_cutoff: 0.68,
  };
}

function clamp01(v: number): number {
  return Number.isFinite(v) ? Math.min(1, Math.max(0, v)) : 0;
}

/**
 * Observable store for NULLFUNK NF-01.
 * Drives both the 3D Web viewer and the Android faceplate screen.
 * Supports live engine snapshots (`live = true`) with seamless mock fallback (`mock = true`)
 * and two-way `onCommand` dispatch for WASM AudioWorklet / Android JNI bridges.
 */
export class RadioStore {
  snapshot: RadioSnapshot = initialSnapshot(94.2);
  controls: RadioControls = {
    tuner: (94.2 - FM_MIN) / (FM_MAX - FM_MIN),
    band: 0,
    sweep: 0.62,
    volume: 0.78,
    gain: 0.55,
    balance: 0.5,
  };
  world: WorldState = createDefaultWorldState();
  modelActivity: ModelActivity = createDefaultModelActivity();
  /** Active OLED visual mode. */
  layout: LayoutName = 'Wireframe';
  /** Active OLED instrument palette. */
  palette: PaletteName = 'NF-01 Amber';
  /** True once a real snapshot has been pushed from a host engine; the mock then yields. */
  live = false;
  /** Mock generator on/off when no live engine is attached. */
  mock = true;
  /** Physical transport keys on the device. */
  transport: TransportState = { playing: true, recording: false };
  /** Optional primary command callback for host engines (WASM / Android JNI). */
  onCommand?: CommandListener;

  private listeners = new Set<Listener>();
  private commandListeners = new Set<CommandListener>();
  private time = 0;
  private lastStation = '';

  subscribe = (l: Listener): (() => void) => {
    this.listeners.add(l);
    return () => {
      this.listeners.delete(l);
    };
  };

  addCommandListener = (l: CommandListener): (() => void) => {
    this.commandListeners.add(l);
    return () => {
      this.commandListeners.delete(l);
    };
  };

  private emit(): void {
    this.listeners.forEach((l) => l());
  }

  private dispatchCommand(cmd: RadioCommand): void {
    this.onCommand?.(cmd);
    this.commandListeners.forEach((l) => l(cmd));
  }

  getLayout(): LayoutName {
    return this.layout;
  }

  setLayout(name: LayoutName): void {
    if (this.layout === name) return;
    this.layout = name;
    this.emit();
  }

  getPalette(): PaletteName {
    return this.palette;
  }

  setPalette(name: PaletteName): void {
    if (this.palette === name) return;
    this.palette = name;
    this.emit();
  }

  /** Update live AI model activity state (loading / thinking / generating / ready / fallback / error). */
  setModelActivity(partial: Partial<ModelActivity>): void {
    const prev = this.modelActivity;
    const nextPhase = partial.phase ?? prev.phase;
    const wasActive = ACTIVE_MODEL_PHASES.has(prev.phase);
    const isActive = ACTIVE_MODEL_PHASES.has(nextPhase);

    let startedAtMs = partial.startedAtMs !== undefined ? partial.startedAtMs : prev.startedAtMs;
    let lastLatencyMs =
      partial.lastLatencyMs !== undefined ? partial.lastLatencyMs : prev.lastLatencyMs;

    if (isActive && !wasActive && partial.startedAtMs === undefined) {
      startedAtMs = Date.now();
    } else if (!isActive && wasActive) {
      if (nextPhase === 'ready' && prev.startedAtMs && partial.lastLatencyMs === undefined) {
        lastLatencyMs = Math.max(0, Date.now() - prev.startedAtMs);
      }
      if (partial.startedAtMs === undefined) {
        startedAtMs = undefined;
      }
    }

    this.modelActivity = {
      ...prev,
      ...partial,
      phase: nextPhase,
      startedAtMs,
      lastLatencyMs,
    };
    this.emit();
  }

  /** Feed a real-time snapshot from the Rust audio engine (WASM / WebSocket / Android JNI). */
  setSnapshot(s: RadioSnapshot): void {
    this.live = true;
    this.snapshot = {
      ...s,
      reverb_mix: s.reverb_mix ?? this.snapshot.reverb_mix,
      delay_mix: s.delay_mix ?? this.snapshot.delay_mix,
      filter_cutoff: s.filter_cutoff ?? this.snapshot.filter_cutoff,
    };
    const clampedFreq = Math.min(FM_MAX, Math.max(FM_MIN, s.frequency_mhz));
    this.controls.tuner = (clampedFreq - FM_MIN) / (FM_MAX - FM_MIN);
    this.controls.sweep = clamp01(s.energy);
    this.lastStation = s.station_name;
    this.emit();
  }

  /** Update wasteland WorldState (accepts Rust `day_count` alias as well as `day`). */
  setWorldState(w: Partial<WorldState> & { day_count?: number }): void {
    const nextDay =
      typeof w.day === 'number'
        ? w.day
        : typeof w.day_count === 'number'
          ? w.day_count
          : this.world.day;
    this.world = {
      ...this.world,
      ...w,
      day: nextDay,
      solar_kp: Math.max(0, Math.min(9, Math.round(w.solar_kp ?? this.world.solar_kp))),
      battery_pct: Math.max(0, Math.min(100, Math.round(w.battery_pct ?? this.world.battery_pct))),
    };
    this.emit();
  }

  /** Set a physical control knob and notify the host engine. */
  setControl<K extends keyof RadioControls>(key: K, value: RadioControls[K]): void {
    this.controls[key] = value;
    if (key === 'tuner') {
      this.tune(FM_MIN + (value as number) * (FM_MAX - FM_MIN));
      return;
    }
    if (key === 'sweep') {
      this.snapshot.energy = clamp01(value as number);
    }
    this.dispatchCommand({ type: 'control', key, value: Number(value) });
    this.emit();
  }

  /** Set a DSP macro slider (`energy`, `radio_static`/`static`, `tape_wear`/`tape`, `rain`, `reverb`, `delay`, `cutoff`, `mood`, `space`). */
  setMacro(name: MacroName, value: number): void {
    const v = clamp01(value);
    if (name === 'energy') {
      this.snapshot.energy = v;
      this.controls.sweep = v;
    } else if (name === 'radio_static' || name === 'static') {
      this.snapshot.radio_static = v;
    } else if (name === 'tape_wear' || name === 'tape') {
      this.snapshot.tape_wear = v;
    } else if (name === 'rain') {
      this.snapshot.ambience = v;
    } else if (name === 'reverb') {
      this.snapshot.reverb_mix = v;
      this.snapshot.space_macro = v;
    } else if (name === 'delay') {
      this.snapshot.delay_mix = v;
    } else if (name === 'cutoff') {
      this.snapshot.filter_cutoff = v;
    } else if (name === 'mood') {
      this.snapshot.mood_macro = v;
    } else if (name === 'space') {
      this.snapshot.space_macro = v;
    }
    this.dispatchCommand({ type: 'macro', name, value: v });
    this.emit();
  }

  /** Record / Play / Stop keys. */
  transportAction(action: 'rec' | 'play' | 'stop'): void {
    const t = this.transport;
    if (action === 'rec') t.recording = !t.recording;
    if (action === 'play') {
      t.playing = true;
      if (!this.live) this.mock = true;
    }
    if (action === 'stop') {
      t.playing = false;
      t.recording = false;
      if (!this.live) this.mock = false;
    }
    this.snapshot.dj_log = t.recording
      ? 'Recording the broadcast…'
      : t.playing
        ? `Playing ${this.snapshot.station_name}`
        : 'Stopped.';
    this.dispatchCommand({
      type: 'transport',
      action,
      playing: t.playing,
      recording: t.recording,
    });
    this.emit();
  }

  /** Tune to an FM frequency (87.5–108.0 MHz). */
  tune(mhz: number): void {
    const f = Math.round(Math.min(FM_MAX, Math.max(FM_MIN, mhz)) * 10) / 10;
    const { station, signal } = stationForFrequency(f);
    const s = this.snapshot;
    s.frequency_mhz = f;
    s.signal_strength = signal;
    if (!this.live) {
      s.radio_static = Math.max(0.05, 1 - signal);
    }
    this.controls.tuner = (f - FM_MIN) / (FM_MAX - FM_MIN);
    if (station.name !== this.lastStation) {
      this.lastStation = station.name;
      s.station_name = station.name;
      s.current_genre = station.genre;
      s.current_key = station.default_key;
      s.bpm = station.default_bpm;
      if (!this.live) s.bar_counter = 0;
    }
    s.dj_log =
      signal > 0.6
        ? `Locked on ${station.name} · ${station.default_key}`
        : 'Searching… static on the dial';
    this.dispatchCommand({ type: 'tune', frequency_mhz: f });
    this.emit();
  }

  /** Jump directly to one of the 28 canonical genres. */
  selectGenre(genre: LiveGenre): void {
    const st = stationForGenre(genre);
    const s = this.snapshot;
    s.frequency_mhz = st.frequency_mhz;
    s.signal_strength = 1;
    s.station_name = st.name;
    s.current_genre = st.genre;
    s.current_key = st.default_key;
    s.bpm = st.default_bpm;
    if (!this.live) {
      s.radio_static = 0.08;
      s.bar_counter = 0;
    }
    this.lastStation = st.name;
    this.controls.tuner = (st.frequency_mhz - FM_MIN) / (FM_MAX - FM_MIN);
    s.dj_log = `Tuned ${st.display_name} · ${st.name}`;
    this.dispatchCommand({
      type: 'select_genre',
      genre: st.genre,
      frequency_mhz: st.frequency_mhz,
    });
    this.emit();
  }

  /** Step to the next (+1) or previous (-1) station on the FM dial. */
  seek(dir: 1 | -1): void {
    const st = seekStation(this.snapshot.frequency_mhz, dir);
    this.tune(st.frequency_mhz);
    this.dispatchCommand({ type: 'seek', dir, station: st });
  }

  /** Submit a freeform DJ prompt / survivor field log to the host AI director. */
  directPrompt(prompt: string): void {
    const clean = prompt.trim();
    if (!clean) return;
    this.snapshot.dj_log = `RX LOG: "${clean}" — steering broadcast…`;
    this.dispatchCommand({ type: 'direct_prompt', prompt: clean });
    this.emit();
  }

  /** Mock generator: advances bars/sections and synthesizes scope + meters when offline/standalone. */
  tick(dt: number): void {
    if (!Number.isFinite(dt) || dt < 0) return;
    this.time += Math.min(dt, 0.25);
    if (this.live || !this.mock) return;
    const s = this.snapshot;
    const c = this.controls;
    const bpm = s.bpm ?? GENRE_BPM[s.current_genre] ?? 124;
    const beats = (this.time * bpm) / 60;
    s.bar_counter = Math.floor(beats / 4);
    s.section_name = SECTIONS[Math.floor(s.bar_counter / 8) % SECTIONS.length];

    const beatPhase = beats % 1;
    const kick = Math.exp(-beatPhase * 9) * (0.4 + 0.6 * s.energy);
    const t = this.time;
    const noise = s.radio_static;
    const wave = s.scope_wave;
    for (let i = 0; i < wave.length; i++) {
      const x = i / wave.length;
      const hat = Math.exp(-((beats * 2) % 1) * 18) * s.energy;
      let v =
        Math.sin(2 * Math.PI * (x * 3 + t * 0.7)) * 0.35 * s.signal_strength +
        Math.sin(2 * Math.PI * (x * 11 + t * 2.3)) * 0.18 * s.energy * s.signal_strength +
        Math.sin(2 * Math.PI * (x * 23 + t * 3.1)) * 0.09 * s.energy * s.signal_strength +
        Math.sin(2 * Math.PI * (x * 47 + t * 5.3)) * 0.05 * s.signal_strength +
        Math.sin(2 * Math.PI * x * 1.5) * kick * 0.6 * s.signal_strength +
        (Math.random() * 2 - 1) * hat * 0.25 * s.signal_strength;
      v += (Math.random() * 2 - 1) * (0.06 + noise * 0.7);
      wave[i] = Math.max(-1, Math.min(1, v * (0.4 + c.gain * 1.2)));
    }
    const level = Math.min(
      1,
      (0.25 + kick * 0.7 + Math.random() * 0.08) * c.volume * (0.5 + c.gain),
    );
    s.meter_l = level * Math.min(1, (1 - c.balance) * 2);
    s.meter_r = level * Math.min(1, c.balance * 2);
    this.emit();
  }
}

export const radio = new RadioStore();
