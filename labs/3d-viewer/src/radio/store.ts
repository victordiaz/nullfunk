import { FM_MAX, FM_MIN, GENRE_BPM, type LiveGenre, stationForFrequency } from './stations';

/**
 * Same shape (and snake_case names) as `RadioSnapshot` in src/engine/live.rs,
 * so a snapshot serialized by the radio generator can be passed straight to
 * `radio.setSnapshot()`.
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
}

/** What the physical controls on the device set (all 0..1 unless noted). */
export interface RadioControls {
  /** Knob 0 "Tuner" — drives `frequency_mhz`. */
  tuner: number;
  /** Knob 1 "Band" — 3-position selector for the screen page. */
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

export const BAND_PAGES = ['STATION', 'SCOPE', 'MIX'] as const;

type Listener = () => void;

const SECTIONS = ['INTRO', 'GROOVE', 'BUILD', 'DROP', 'BREAKDOWN', 'OUTRO'];
const SCOPE_LEN = 256;

function initialSnapshot(mhz: number): RadioSnapshot {
  const { station, signal } = stationForFrequency(mhz);
  return {
    endless_mode: true,
    frequency_mhz: mhz,
    station_name: station.name,
    signal_strength: signal,
    dj_log: `Locked on ${station.name}.`,
    current_genre: station.genre,
    current_key: station.default_key,
    energy: 0.6,
    mutation_rate: 0.3,
    radio_static: 1 - signal,
    tape_wear: 0.2,
    bar_counter: 0,
    morph_bars_remaining: 0,
    ambience: 0.3,
    vinyl_overlay: 0.1,
    night_overlay: 0,
    overlay_density: 0.3,
    active_overlay_count: 2,
    mood_macro: 0.5,
    space_macro: 0.4,
    section_name: SECTIONS[0],
    meter_l: 0,
    meter_r: 0,
    scope_wave: new Array(SCOPE_LEN).fill(0),
  };
}

/**
 * Tiny observable store for the radio. The viewer reads it every frame to
 * draw the screen; the controls write to it. With no live engine attached a
 * mock generator animates it (see `tick`).
 */
class RadioStore {
  snapshot: RadioSnapshot = initialSnapshot(95.1);
  controls: RadioControls = {
    tuner: (95.1 - FM_MIN) / (FM_MAX - FM_MIN),
    band: 0,
    sweep: 0.6,
    volume: 0.7,
    gain: 0.5,
    balance: 0.5,
  };
  /** True once a real snapshot has been pushed; the mock then stops. */
  live = false;
  /** Mock generator on/off (debug panel, Play/Stop keys). */
  mock = true;
  /** Transport keys on the device. */
  transport = { playing: true, recording: false };
  private listeners = new Set<Listener>();
  private time = 0;
  private lastStation = '';

  subscribe = (l: Listener) => {
    this.listeners.add(l);
    return () => this.listeners.delete(l);
  };
  private emit() {
    this.listeners.forEach((l) => l());
  }

  /** Feed a snapshot from the radio generator (e.g. from a WebSocket or MCP call). */
  setSnapshot(s: RadioSnapshot) {
    this.live = true;
    this.snapshot = s;
    this.controls.tuner = (s.frequency_mhz - FM_MIN) / (FM_MAX - FM_MIN);
    this.emit();
  }

  setControl<K extends keyof RadioControls>(key: K, value: RadioControls[K]) {
    this.controls[key] = value;
    if (key === 'tuner') this.tune(FM_MIN + (value as number) * (FM_MAX - FM_MIN));
    if (key === 'sweep') this.snapshot.energy = value as number;
    this.emit();
  }

  /** Record / Play / Stop keys. Play and Stop run or freeze the mock generator. */
  transportAction(action: 'rec' | 'play' | 'stop') {
    const t = this.transport;
    if (action === 'rec') t.recording = !t.recording;
    if (action === 'play') {
      t.playing = true;
      this.mock = true;
    }
    if (action === 'stop') {
      t.playing = false;
      t.recording = false;
      this.mock = false;
    }
    this.snapshot.dj_log = t.recording ? 'Recording the broadcast…' : t.playing ? `Playing ${this.snapshot.station_name}` : 'Stopped.';
    this.emit();
  }

  /** Tune to a frequency: updates station, signal and static like the engine does. */
  tune(mhz: number) {
    const f = Math.round(Math.min(FM_MAX, Math.max(FM_MIN, mhz)) * 10) / 10;
    const { station, signal } = stationForFrequency(f);
    const s = this.snapshot;
    s.frequency_mhz = f;
    s.signal_strength = signal;
    s.radio_static = 1 - signal;
    this.controls.tuner = (f - FM_MIN) / (FM_MAX - FM_MIN);
    if (station.name !== this.lastStation) {
      this.lastStation = station.name;
      s.station_name = station.name;
      s.current_genre = station.genre;
      s.current_key = station.default_key;
      s.bar_counter = 0;
    }
    s.dj_log = signal > 0.6 ? `Locked on ${station.name} · ${station.default_key}` : 'Searching… static on the dial';
    this.emit();
  }

  /** Mock generator: advances bars/sections and synthesizes scope + meters. */
  tick(dt: number) {
    this.time += dt;
    if (this.live || !this.mock) return;
    const s = this.snapshot;
    const c = this.controls;
    const bpm = GENRE_BPM[s.current_genre];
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
      const hat = Math.exp(-((beats * 2) % 1) * 18) * s.energy; // off-beat hi-hats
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
    const level = Math.min(1, (0.25 + kick * 0.7 + Math.random() * 0.08) * c.volume * (0.5 + c.gain));
    s.meter_l = level * Math.min(1, (1 - c.balance) * 2);
    s.meter_r = level * Math.min(1, c.balance * 2);
    this.emit();
  }
}

export const radio = new RadioStore();
