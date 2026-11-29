import { useEffect, useState } from 'react';
import {
  GENRE_BPM,
  GENRE_BY_SLUG,
  radio,
  type LiveGenre,
  type MacroName,
  type ModelActivity,
  type ModelPhase,
} from '@nullfunk/screen';

/** What the synth overlay shows: a throttled, comparable copy of the radio store. */
export interface RadioUiState {
  frequencyMhz: number;
  stationName: string;
  genre: LiveGenre;
  key: string;
  bpm: number;
  energy: number;
  radioStatic: number;
  tapeWear: number;
  rain: number;
  reverb: number;
  delay: number;
  cutoff: number;
  playing: boolean;
  recording: boolean;
  modelActivity: ModelActivity;
}

export const ACTIVE_MODEL_PHASES = new Set<ModelPhase>(['loading', 'thinking', 'generating', 'applying']);

/** Engine cutoff (Hz or 0..1) → slider position. Inverse of 120 · 150^v. */
function normalizeCutoff(raw: number | undefined): number {
  if (raw === undefined || !Number.isFinite(raw)) return 0.68;
  if (raw <= 1) return Math.max(0, Math.min(1, raw));
  const v = Math.log(Math.max(80, raw) / 120) / Math.log(150);
  return Math.max(0, Math.min(1, v));
}

export function formatCutoffHz(norm: number): string {
  const hz = Math.round(120 * Math.pow(150, Math.max(0, Math.min(1, norm))));
  return hz >= 1000 ? `${(hz / 1000).toFixed(1)}k` : `${hz}`;
}

function read(): RadioUiState {
  const s = radio.snapshot;
  const g = GENRE_BY_SLUG[s.current_genre];
  return {
    frequencyMhz: s.frequency_mhz,
    stationName: s.station_name,
    genre: s.current_genre,
    key: s.current_key || g?.defaultKey || 'F minor',
    bpm: Math.round(s.bpm ?? GENRE_BPM[s.current_genre] ?? 124),
    energy: s.energy,
    radioStatic: s.radio_static,
    tapeWear: s.tape_wear,
    rain: s.ambience,
    reverb: s.reverb_mix ?? s.space_macro ?? 0.34,
    delay: s.delay_mix ?? 0.32,
    cutoff: normalizeCutoff(s.filter_cutoff),
    playing: radio.transport.playing,
    recording: radio.transport.recording,
    modelActivity: { ...radio.modelActivity },
  };
}

const near = (a: number, b: number, eps = 0.005) => Math.abs(a - b) < eps;

function same(a: RadioUiState, b: RadioUiState): boolean {
  const ma = a.modelActivity;
  const mb = b.modelActivity;
  return (
    near(a.frequencyMhz, b.frequencyMhz, 0.05) &&
    a.stationName === b.stationName &&
    a.genre === b.genre &&
    a.key === b.key &&
    a.bpm === b.bpm &&
    near(a.energy, b.energy) &&
    near(a.radioStatic, b.radioStatic) &&
    near(a.tapeWear, b.tapeWear) &&
    near(a.rain, b.rain) &&
    near(a.reverb, b.reverb) &&
    near(a.delay, b.delay) &&
    near(a.cutoff, b.cutoff) &&
    a.playing === b.playing &&
    a.recording === b.recording &&
    ma.phase === mb.phase &&
    ma.backend === mb.backend &&
    ma.modelName === mb.modelName &&
    ma.detail === mb.detail &&
    ma.startedAtMs === mb.startedAtMs &&
    ma.lastLatencyMs === mb.lastLatencyMs
  );
}

/** Subscribe to the radio store; re-renders only when something visible changes. */
export function useRadioUi(): RadioUiState {
  const [ui, setUi] = useState<RadioUiState>(read);
  useEffect(
    () =>
      radio.subscribe(() => {
        const next = read();
        setUi((prev) => (same(prev, next) ? prev : next));
      }),
    [],
  );
  return ui;
}

export interface MacroSpec {
  id: MacroName;
  /** Two- or three-letter tag under the fader. */
  tag: string;
  name: string;
  value: (ui: RadioUiState) => number;
  format: (v: number) => string;
}

const pct = (v: number) => `${Math.round(v * 100)}`;

export const DSP_MACROS: readonly MacroSpec[] = [
  { id: 'energy', tag: 'NRG', name: 'Energy', value: (u) => u.energy, format: pct },
  { id: 'radio_static', tag: 'STA', name: 'Static', value: (u) => u.radioStatic, format: pct },
  { id: 'tape_wear', tag: 'TPE', name: 'Tape wear', value: (u) => u.tapeWear, format: pct },
  { id: 'rain', tag: 'RAI', name: 'Rain', value: (u) => u.rain, format: pct },
  { id: 'reverb', tag: 'REV', name: 'Reverb', value: (u) => u.reverb, format: pct },
  { id: 'delay', tag: 'DLY', name: 'Delay', value: (u) => u.delay, format: pct },
  { id: 'cutoff', tag: 'CUT', name: 'Filter cutoff (Hz)', value: (u) => u.cutoff, format: formatCutoffHz },
];
