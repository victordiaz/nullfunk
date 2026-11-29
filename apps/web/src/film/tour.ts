import { useSyncExternalStore } from 'react';
import * as THREE from 'three';
import { sceneData } from '../scene/sceneData';
import { wasmAudio } from '../audio/wasmAudioEngine';

/**
 * The film and the live synth share the speakers. While the film runs, its narration +
 * demo track are heard and the Rust synth keeps running muted, so the device's screen
 * stays live; leaving the film unmutes it. Both happen inside a click, so the browser
 * lets audio start.
 */
function ensureSynthRunning() {
  const { phase } = wasmAudio.getState();
  if (phase !== 'running' && phase !== 'loading' && phase !== 'error') void wasmAudio.unlockAndPlay();
}
function pauseSynthForFilm() {
  wasmAudio.setMuted(true);
  ensureSynthRunning();
}
function resumeSynthAfterFilm() {
  wasmAudio.setMuted(false);
  ensureSynthRunning();
}

/**
 * NULLFUNK NF-01 Product Film Timeline.
 * Drives presenters (Hologram), motorized-slider commercial camera (CameraRig),
 * Chatterbox narration + SFX + pre-generated NF-01 demo audio (TourAudio),
 * subtitles (Narration), and in-scene overlays (CommercialOverlays).
 */

export type Role = 'A' | 'B';
export type Beat = 'wave' | 'chat' | 'passionate' | 'raised' | 'open' | 'rightOpen' | 'listen' | 'agree' | 'shrug' | 'idle';
export type CamMove =
  | 'introMacro'
  | 'heroGlide'
  | 'imanolMedium'
  | 'dialMacro'
  | 'displayMacro'
  | 'jsonRead'
  | 'victorMedium'
  | 'chassisSweep'
  | 'twoShotCalm'
  | 'heroLow'
  | 'pullbackWide'
  | 'outroHold';

export type OverlayKind =
  | 'intro'
  | 'why'
  | 'why-thesis'
  | 'demo-dial'
  | 'demo-live-dial'
  | 'demo-prompt'
  | 'json-preset-1'
  | 'json-preset-2'
  | 'stack'
  | 'partners-ai'
  | 'partners'
  | 'targets'
  | 'outro';

export type DemoCue = 'dial-sweep' | 'prompt-preset-1' | 'apply-preset-1' | 'apply-preset-2';

export interface DemoPresetPair {
  index: string;
  file: string;
  input: string;
  footer: string;
  directive: {
    station_name: string;
    dj_log: string;
    genre: string;
    bpm: number;
    key: string;
    energy: number;
    mutation_rate: number;
    filter_mode: string;
    filter_cutoff: number;
    filter_resonance: number;
    radio_static: number;
    tape_wear: number;
    delay_mix: number;
    reverb_mix: number;
    transition_bars: number;
    muted_roles: string[];
  };
}

/** First two prerecorded offline SLM pairs from assets/demo-presets/ (no live LLM required). */
export const DEMO_PRESET_1: DemoPresetPair = {
  index: '01',
  file: 'assets/demo-presets/01_chamber_classical.json',
  input: 'rain on the cracked conservatory glass',
  footer: 'Preset 01 · Chamber Classical (D harmonic minor) · Clamped in safe Rust',
  directive: {
    station_name: 'CONSERVATORY RUIN // CHAMBER',
    dj_log:
      'Glass roof intact over the recital hall. Acoustic piano, cello, and strings in D harmonic minor with cathedral reverb.',
    genre: 'classical',
    bpm: 94,
    key: 'D harmonic minor',
    energy: 0.5,
    mutation_rate: 0.34,
    filter_mode: 'low_pass',
    filter_cutoff: 10200.0,
    filter_resonance: 0.1,
    radio_static: 0.06,
    tape_wear: 0.18,
    delay_mix: 0.14,
    reverb_mix: 0.62,
    transition_bars: 1,
    muted_roles: ['drums', 'dub-stab'],
  },
};

export const DEMO_PRESET_2: DemoPresetPair = {
  index: '02',
  file: 'assets/demo-presets/02_acid_reactor_303.json',
  input: 'copper wire sparking in the bunker',
  footer: 'Preset 02 · Acid Reactor 303 (A minor, 126 BPM) · Clamped in safe Rust',
  directive: {
    station_name: 'ACID REACTOR // 303 CORE',
    dj_log:
      'Reactor coolant humming at 126 BPM. Pushing 303 resonance into the red with crisp 909 hats and tight dub echoes.',
    genre: 'acid-house',
    bpm: 126,
    key: 'A minor',
    energy: 0.86,
    mutation_rate: 0.56,
    filter_mode: 'low_pass',
    filter_cutoff: 9200.0,
    filter_resonance: 0.54,
    radio_static: 0.05,
    tape_wear: 0.14,
    delay_mix: 0.34,
    reverb_mix: 0.2,
    transition_bars: 1,
    muted_roles: [],
  },
};

/** Seconds inside demo2b spent typing Preset 02's input before revealing its JSON & applying audio. */
export const DEMO_PRESET_2_PROMPT_SECS = 2.2;
export type MusicCue = 'off' | 'bed' | 'swell' | 'fade';

export interface Line {
  id: string;
  act?: string;
  speaker: Role | 'both' | 'none';
  text: string;
  secs: number;
  A: Beat;
  B: Beat;
  present?: Role;
  cam: CamMove;
  audio?: string;
  sfx?: string;
  overlay?: OverlayKind;
  demoCue?: DemoCue;
  music?: MusicCue;
  /** shallow DOF bokeh intensity for this shot */
  bokeh?: number;
}

export const SPEAKERS: Record<Role | 'both' | 'none', string> = {
  A: 'Victor',
  B: 'Imanol',
  both: 'Victor & Imanol',
  none: '',
};

/** Presenter spots beside the NF-01 (30 cm wide): + along = knob end, + across = behind. */
export const SPOTS: Record<Role, { along: number; across: number }> = {
  A: { along: 0.27, across: -0.02 },
  B: { along: -0.27, across: -0.02 },
};

export const NARRATION: Line[] = [
  {
    id: 'intro',
    act: 'INTRO',
    speaker: 'none',
    text: '',
    secs: 4.0,
    A: 'idle',
    B: 'idle',
    cam: 'introMacro',
    sfx: 'audio/sfx/intro-poweron.mp3',
    overlay: 'intro',
    music: 'off',
    bokeh: 2.2,
  },
  {
    id: '01',
    act: 'THE WHY',
    speaker: 'A',
    text: "Hi, I'm Victor. Imagine all the satellites and broadcast towers are gone, and this weathered box is the last radio left. This is NULLFUNK NF-01.",
    secs: 11.0,
    A: 'open',
    B: 'listen',
    present: 'A',
    cam: 'heroGlide',
    audio: 'audio/narration/line-01.mp3',
    overlay: 'why',
    music: 'off',
    bokeh: 1.0,
  },
  {
    id: '02',
    act: 'THE WHY',
    speaker: 'B',
    text: "I'm Imanol. Cloud music models stop working the second you lose signal, and asking a local model to write raw MIDI is slow. So we split the job.",
    secs: 10.5,
    A: 'agree',
    B: 'passionate',
    present: 'B',
    cam: 'imanolMedium',
    audio: 'audio/narration/line-02.mp3',
    overlay: 'why-thesis',
    music: 'bed',
    bokeh: 1.7,
  },
  {
    id: '03',
    act: 'THE WHAT',
    speaker: 'A',
    text: 'A pure Rust audio engine generates endless music across twenty-eight genres right on the device. Turn the dial, and every station is synthesized live.',
    secs: 11.0,
    A: 'rightOpen',
    B: 'listen',
    present: 'A',
    cam: 'dialMacro',
    audio: 'audio/narration/line-03.mp3',
    sfx: 'audio/sfx/dial-tune.mp3',
    overlay: 'demo-dial',
    music: 'bed',
    bokeh: 2.1,
  },
  {
    id: 'demo1',
    act: 'LIVE DEMO',
    speaker: 'none',
    text: '',
    secs: 6.0,
    A: 'listen',
    B: 'agree',
    cam: 'displayMacro',
    overlay: 'demo-live-dial',
    demoCue: 'dial-sweep',
    music: 'off',
    bokeh: 1.8,
  },
  {
    id: '04',
    act: 'THE WHAT',
    speaker: 'B',
    text: 'You can also type a scene or a feeling. Watch how two short phrases turn into live JSON directives—completely offline.',
    secs: 8.5,
    A: 'listen',
    B: 'raised',
    present: 'B',
    cam: 'displayMacro',
    audio: 'audio/narration/line-04.mp3',
    sfx: 'audio/sfx/holo-chime.mp3',
    overlay: 'demo-prompt',
    demoCue: 'prompt-preset-1',
    music: 'bed',
    bokeh: 1.7,
  },
  {
    id: 'demo2a',
    act: 'LIVE DEMO · 01',
    speaker: 'none',
    text: '',
    secs: 7.5,
    A: 'agree',
    B: 'open',
    cam: 'chassisSweep',
    overlay: 'json-preset-1',
    demoCue: 'apply-preset-1',
    music: 'off',
    bokeh: 1.8,
  },
  {
    id: 'demo2b',
    act: 'LIVE DEMO · 02',
    speaker: 'none',
    text: '',
    secs: 8.5,
    A: 'open',
    B: 'agree',
    cam: 'displayMacro',
    overlay: 'json-preset-2',
    demoCue: 'apply-preset-2',
    music: 'off',
    bokeh: 1.8,
  },
  {
    id: '05',
    act: 'THE HOW',
    speaker: 'A',
    text: 'Under the hood, one safe Rust codebase with zero unsafe code compiles to WebAssembly for this 3D studio, to a desktop app, and to a native Android library.',
    secs: 11.0,
    A: 'chat',
    B: 'agree',
    present: 'A',
    cam: 'victorMedium',
    audio: 'audio/narration/line-05.mp3',
    overlay: 'stack',
    music: 'bed',
    bokeh: 1.6,
  },
  {
    id: '06',
    act: 'THE HOW',
    speaker: 'B',
    text: 'We built the whole project using Google DeepMind models and the Antigravity agent. Gemini also generated our training set, which we distilled with Distil Labs into a 378 megabyte offline DJ.',
    secs: 13.0,
    A: 'listen',
    B: 'passionate',
    present: 'B',
    cam: 'imanolMedium',
    audio: 'audio/narration/line-06.mp3',
    overlay: 'partners-ai',
    music: 'bed',
    bokeh: 1.6,
  },
  {
    id: '07',
    act: 'PARTNERS',
    speaker: 'A',
    text: 'Tavily grounded our twenty-eight genres and microtonal scales with live music theory research, and Aikido audited our code and dependencies for security.',
    secs: 11.0,
    A: 'open',
    B: 'agree',
    cam: 'twoShotCalm',
    audio: 'audio/narration/line-07.mp3',
    sfx: 'audio/sfx/holo-chime.mp3',
    overlay: 'partners',
    music: 'bed',
    bokeh: 1.1,
  },
  {
    id: '08',
    act: 'OFFLINE',
    speaker: 'B',
    text: 'Put it in airplane mode on a laptop, a browser, or an Android phone in your pocket, and it keeps playing.',
    secs: 8.0,
    A: 'agree',
    B: 'open',
    present: 'B',
    cam: 'heroLow',
    audio: 'audio/narration/line-08.mp3',
    overlay: 'targets',
    music: 'bed',
    bokeh: 1.5,
  },
  {
    id: '09',
    act: 'OUTRO',
    speaker: 'A',
    text: 'The airwaves are dead. The radio plays on. Thanks for listening.',
    secs: 5.5,
    A: 'wave',
    B: 'wave',
    cam: 'pullbackWide',
    audio: 'audio/narration/line-09.mp3',
    overlay: 'outro',
    music: 'swell',
    bokeh: 0.9,
  },
  {
    id: 'outro',
    act: 'OUTRO',
    speaker: 'none',
    text: '',
    secs: 4.5,
    A: 'idle',
    B: 'idle',
    cam: 'outroHold',
    sfx: 'audio/sfx/outro-resolve.mp3',
    overlay: 'outro',
    music: 'fade',
    bokeh: 1.2,
  },
];

export const TOUR_SECS = NARRATION.reduce((s, l) => s + l.secs, 0);

export function lineAt(t: number) {
  const clamped = Math.max(0, Math.min(t, TOUR_SECS - 0.001));
  let x = clamped;
  for (let i = 0; i < NARRATION.length; i++) {
    if (x < NARRATION[i].secs) return { index: i, line: NARRATION[i], local: x };
    x -= NARRATION[i].secs;
  }
  const last = NARRATION.length - 1;
  return { index: last, line: NARRATION[last], local: NARRATION[last].secs };
}

// ── shared state: tour clock + playback ───────────────────────────────────────
export const tour = {
  active: true,
  /** starts paused on the minimal launch slate so one click unlocks full sound */
  started: false,
  sceneReady: false,
  paused: false,
  muted: false,
  now: 0,
  seekSeq: 0,
  restart: false,
  focus: new THREE.Vector3(),
  bokeh: 1.2,
};

const listeners = new Set<() => void>();
const notify = () => listeners.forEach((l) => l());

export function setSceneReady(ready: boolean) {
  if (tour.sceneReady === ready) return;
  tour.sceneReady = ready;
  notify();
}

let audioUnlocker: (() => void) | null = null;
export function registerAudioUnlocker(fn: (() => void) | null) {
  audioUnlocker = fn;
}

export function setTourActive(on: boolean) {
  const was = tour.active;
  tour.active = on;
  if (on) {
    tour.now = 0;
    tour.seekSeq += 1;
    tour.paused = false;
    tour.restart = true;
    pauseSynthForFilm();
  } else if (was) {
    resumeSynthAfterFilm();
  }
  notify();
}

export function startTourFilm() {
  if (!tour.sceneReady) return;
  audioUnlocker?.();
  pauseSynthForFilm();
  tour.active = true;
  tour.started = true;
  tour.paused = false;
  tour.now = 0;
  tour.seekSeq += 1;
  tour.restart = true;
  notify();
}

export function toggleTourPause() {
  if (!tour.started) {
    startTourFilm();
    return;
  }
  tour.paused = !tour.paused;
  notify();
}

export function toggleTourMute() {
  tour.muted = !tour.muted;
  notify();
}

export const IS_RENDER_MODE =
  typeof window !== 'undefined' && new URLSearchParams(window.location.search).get('render') === '1';

export function seekTourTo(seconds: number) {
  tour.now = Math.max(0, Math.min(TOUR_SECS - 0.001, seconds));
  tour.seekSeq += 1;
  notify();
}

// Deterministic headless video-render hook (?render=1)
if (typeof window !== 'undefined') {
  (window as unknown as Record<string, unknown>).__nullfunkRender = {
    get duration() {
      return TOUR_SECS;
    },
    isReady: () => tour.sceneReady,
    start: () => {
      tour.active = true;
      tour.started = true;
      tour.paused = true;
      tour.muted = true;
      tour.now = 0;
      notify();
    },
    seekTo: (t: number) => {
      tour.now = Math.max(0, Math.min(TOUR_SECS - 0.001, t));
      notify();
    },
  };
}

function subscribe(l: () => void) {
  listeners.add(l);
  return () => listeners.delete(l);
}

export function useTourActive() {
  return useSyncExternalStore(subscribe, () => tour.active);
}
export function useTourStarted() {
  return useSyncExternalStore(subscribe, () => tour.started);
}
export function useTourPaused() {
  return useSyncExternalStore(subscribe, () => tour.paused);
}
export function useTourMuted() {
  return useSyncExternalStore(subscribe, () => tour.muted);
}
export function useSceneReady() {
  return useSyncExternalStore(subscribe, () => tour.sceneReady);
}

// ── commercial product-film camera choreography ──────────────────────────────
// Every shot is a calm, motorized linear slider move with telephoto/cinema lenses
// (45mm–85mm) and clean editorial cuts between beats — never fast orbits or whip pans.
const radio = sceneData.radio;
const yaw = THREE.MathUtils.degToRad(radio.yawDeg);
const C = new THREE.Vector3(...radio.position);
const UP = new THREE.Vector3(0, 1, 0);
const FRONT = new THREE.Vector3(Math.sin(yaw), 0, Math.cos(yaw));
const SIDE = new THREE.Vector3(Math.cos(yaw), 0, -Math.sin(yaw));

export function spotPosition(role: Role) {
  const s = SPOTS[role];
  return C.clone().addScaledVector(SIDE, s.along).addScaledVector(FRONT, -s.across);
}

export interface CamPose {
  pos: THREE.Vector3;
  target: THREE.Vector3;
  lens: number;
  bokeh: number;
}

const at = (base: THREE.Vector3, f: number, u: number, s: number) =>
  base.clone().addScaledVector(FRONT, f).addScaledVector(UP, u).addScaledVector(SIDE, s);

const smooth = (u: number) => {
  const c = Math.max(0, Math.min(1, u));
  return c * c * (3 - 2 * c);
};

// NF-01 landmarks in the device's frame (metres; front = +FRONT, knob end = +SIDE):
// top plate 0.03 (front) → 0.061 (back) high, screen centre (−0.022 side, +0.022 front),
// knobs at side ≈ 0.113, keys along the back (front −0.092), NULLFUNK on the left wall (side −0.15).
const HEAD = 0.13; // presenter head height (Hologram height 0.22 m)

export function camPose(move: CamMove, rawU: number): CamPose {
  const u = smooth(rawU);
  switch (move) {
    case 'introMacro': {
      // Slow, intimate slider across the brushed faceplate and the screen
      const target = at(C, 0.01, 0.045, -0.07 + 0.09 * u);
      return { target, pos: at(target, 0.3 - 0.03 * u, 0.16, -0.05 + 0.07 * u), lens: 65, bokeh: 2.2 };
    }
    case 'heroGlide': {
      // Classic product push-in from the front-left, high enough to read the floor dimensions
      const target = at(C, 0, 0.03, 0);
      return { target, pos: at(target, 0.82 - 0.08 * u, 0.55 - 0.04 * u, -0.42 + 0.06 * u), lens: 45, bokeh: 0.9 };
    }
    case 'imanolMedium': {
      // Calm 65mm medium portrait on Imanol + partial device silhouette
      const head = spotPosition('B').addScaledVector(UP, HEAD);
      return { target: head, pos: at(head, 0.5 - 0.03 * u, 0.03, 0.14 + 0.03 * u), lens: 65, bokeh: 1.7 };
    }
    case 'dialMacro': {
      // Precision macro slider over the TUNE and VOLUME knobs
      const target = at(C, 0.006, 0.055, 0.113);
      return { target, pos: at(target, 0.26, 0.17 - 0.012 * u, 0.05 - 0.07 * u), lens: 70, bokeh: 2.1 };
    }
    case 'displayMacro': {
      // From the screen, pull out right to reveal the orange leaders and the JSON typed on the floor
      const target = at(C, 0.14 + 0.06 * u, 0.03, 0.1);
      return { target, pos: at(target, 0.52 + 0.06 * u, 0.46 + 0.04 * u, 0.12 + 0.06 * u), lens: 50, bokeh: 1.2 };
    }
    case 'jsonRead': {
      // Slow drift over the DjDirective lying on the floor, the knobs at the top of frame
      const target = at(C, 0.27 + 0.04 * u, 0.0, 0.15);
      return { target, pos: at(target, 0.44 - 0.04 * u, 0.6, 0.03 + 0.04 * u), lens: 46, bokeh: 0.8 };
    }
    case 'victorMedium': {
      // Calm portrait on Victor framed slightly left, JSON card clean on the right
      const head = spotPosition('A').addScaledVector(UP, HEAD);
      return { target: at(head, 0, 0, -0.03), pos: at(head, 0.52 - 0.03 * u, 0.03, -0.16 - 0.03 * u), lens: 62, bokeh: 1.6 };
    }
    case 'chassisSweep': {
      // Low lateral track along the engraved left wall (NULLFUNK), toward the minijack
      const target = at(C, 0.07 - 0.15 * u, 0.03, -0.15);
      return { target, pos: at(target, 0.06, 0.06, -0.36), lens: 55, bokeh: 1.8 };
    }
    case 'twoShotCalm': {
      // Rise over the front so the partners set flat on the floor read, presenters either side
      const target = at(C, 0.12, 0.04, 0);
      return { target, pos: at(target, 0.72 - 0.05 * u, 0.5 + 0.04 * u, -0.04 + 0.08 * u), lens: 44, bokeh: 0.8 };
    }
    case 'heroLow': {
      // Steady low-angle hero shot that shows the wedge profile
      const target = at(C, 0, 0.05, 0);
      return { target, pos: at(target, 0.58 - 0.05 * u, 0.03 + 0.025 * u, 0.15 - 0.06 * u), lens: 52, bokeh: 1.5 };
    }
    case 'pullbackWide': {
      // Slow pull-back revealing the tiled studio floor
      const target = at(C, 0, 0.09, 0);
      return { target, pos: at(target, 0.85 + 0.2 * u, 0.22 + 0.04 * u, 0.02 - 0.05 * u), lens: 42, bokeh: 0.9 };
    }
    case 'outroHold': {
      // Ultra-slow final drift while the end slate fades in
      const target = at(C, 0, 0.09, 0);
      return { target, pos: at(target, 1.05 + 0.07 * u, 0.26, -0.02), lens: 42, bokeh: 1.2 };
    }
  }
}

/**
 * Editorial commercial camera: crisp cuts between distinct shots (no dizzying swoops),
 * while each shot glides smoothly along its motorized slider track.
 */
export function tourCamera(t: number): CamPose {
  const { line, local } = lineAt(t);
  return camPose(line.cam, local / line.secs);
}

// Dev-only handle for jumping around the film from the console: __nf01.seek(seconds)
if (import.meta.env.DEV && typeof window !== 'undefined') {
  (window as unknown as { __nf01: unknown }).__nf01 = {
    tour,
    seek: seekTourTo,
    lineStart: (id: string) => {
      let t = 0;
      for (const l of NARRATION) {
        if (l.id === id) return t;
        t += l.secs;
      }
      return 0;
    },
  };
}
