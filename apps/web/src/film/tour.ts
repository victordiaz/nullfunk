import { useSyncExternalStore } from 'react';
import * as THREE from 'three';
import { sceneData } from '../scene/sceneData';
import { radio as radioStore } from '@nullfunk/screen';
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
  radioStore.setLayout('Mono Deck'); // the film borrows other screen modes for its demos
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
  | 'screenMacro'
  | 'screenToImanol'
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
  | 'json'
  | 'stack'
  | 'partners-ai'
  | 'partners'
  | 'targets'
  | 'outro';

export type DemoCue = 'dial-sweep' | 'prompt-preset' | 'apply-preset';

/** Curated LLM input/output pair from assets/demo-presets/06_eastern_maqam_downtempo.json */
export const DEMO_PRESET_INPUT = 'orange dust drifting across the dry basin';
export const DEMO_PRESET_DIRECTIVE = {
  station_name: 'DESERT RELAY // MAQAM BAYATI',
  dj_log:
    'Quarter-tone signal drifting across the dry basin. Tuning microtonal Maqam Bayati at 92 BPM with warm tape delay.',
  genre: 'downtempo',
  bpm: 92,
  key: 'D maqam bayati',
  energy: 0.62,
  mutation_rate: 0.48,
  filter_mode: 'low_pass',
  filter_cutoff: 7200.0,
  filter_resonance: 0.2,
  radio_static: 0.09,
  tape_wear: 0.28,
  delay_mix: 0.44,
  reverb_mix: 0.54,
  transition_bars: 1,
  muted_roles: [] as string[],
};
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
    secs: 3.0,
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
    secs: 11.9,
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
    secs: 8.9,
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
    secs: 10.6,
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
    secs: 7.2,
    A: 'listen',
    B: 'agree',
    cam: 'screenMacro',
    overlay: 'demo-live-dial',
    demoCue: 'dial-sweep',
    music: 'off',
    bokeh: 1.8,
  },
  {
    id: '04',
    act: 'THE WHAT',
    speaker: 'B',
    text: 'You can also type a scene or a feeling. Watch what happens when we type orange dust drifting across the dry basin.',
    secs: 9.0,
    A: 'listen',
    B: 'raised',
    present: 'B',
    cam: 'screenToImanol',
    audio: 'audio/narration/line-04.mp3',
    sfx: 'audio/sfx/holo-chime.mp3',
    overlay: 'demo-prompt',
    demoCue: 'prompt-preset',
    music: 'bed',
    bokeh: 1.7,
  },
  {
    id: 'demo2',
    act: 'LIVE DEMO',
    speaker: 'none',
    text: '',
    secs: 7.5,
    A: 'agree',
    B: 'open',
    cam: 'jsonRead',
    overlay: 'json',
    demoCue: 'apply-preset',
    music: 'off',
    bokeh: 1.8,
  },
  {
    id: '05',
    act: 'THE HOW',
    speaker: 'A',
    text: 'Under the hood, one safe Rust codebase with zero unsafe code compiles to WebAssembly for this 3D studio, to a desktop app, and to a native Android library.',
    secs: 12.1,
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
    secs: 13.7,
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
    secs: 10.7,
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
    secs: 6.8,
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
    secs: 4.4,
    A: 'wave',
    B: 'wave',
    cam: 'pullbackWide',
    audio: 'audio/narration/line-09.mp3',
    // no end slate yet: it comes in on the final beat, after the last word
    music: 'swell',
    bokeh: 0.9,
  },
  {
    id: 'outro',
    act: 'OUTRO',
    speaker: 'none',
    text: '',
    secs: 4.0,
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

export function seekTourTo(seconds: number) {
  tour.now = Math.max(0, Math.min(TOUR_SECS - 0.05, seconds));
  tour.seekSeq += 1;
  notify();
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
      // frame Imanol with the device beside him (device is toward +SIDE)
      const target = at(head, 0, -0.045, 0.08);
      return { target, pos: at(target, 0.9 - 0.05 * u, 0.12, -0.06 + 0.04 * u), lens: 50, bokeh: 1.3 };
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
    case 'screenMacro': {
      // Tight on the live screen with the backlit keys 1-6 behind it, slow drift right
      const target = at(C, -0.025, 0.045, 0.02 + 0.02 * u);
      return { target, pos: at(target, 0.46 - 0.03 * u, 0.42, -0.06 + 0.06 * u), lens: 50, bokeh: 1.4 };
    }
    case 'screenToImanol': {
      // Hold on the screen while the prompt is typed, then ease over to Imanol
      const a = camPose('screenMacro', 1);
      const b = camPose('imanolMedium', rawU);
      const w = smooth((rawU - 0.3) / 0.5);
      return {
        target: a.target.clone().lerp(b.target, w),
        pos: a.pos.clone().lerp(b.pos, w),
        lens: a.lens + (b.lens - a.lens) * w,
        bokeh: a.bokeh + (b.bokeh - a.bokeh) * w,
      };
    }
    case 'jsonRead': {
      // Slow drift over the DjDirective lying on the floor, the knobs at the top of frame
      // centre of the floor JSON block; steep overhead so every line sits at one focus distance
      const target = at(C, 0.31 + 0.02 * u, 0.0, 0.16);
      return { target, pos: at(target, 0.26 - 0.03 * u, 0.82, 0.03 + 0.03 * u), lens: 42, bokeh: 0.35 };
    }
    case 'victorMedium': {
      // Calm portrait on Victor framed slightly left, JSON card clean on the right
      const head = spotPosition('A').addScaledVector(UP, HEAD);
      // frame Victor with the device beside him (device is toward −SIDE)
      const target = at(head, 0, -0.045, -0.08);
      return { target, pos: at(target, 0.9 - 0.05 * u, 0.12, 0.06 - 0.04 * u), lens: 50, bokeh: 1.3 };
    }
    case 'chassisSweep': {
      // Low lateral track along the engraved left wall (NULLFUNK), toward the minijack
      const target = at(C, 0.07 - 0.15 * u, 0.03, -0.15);
      return { target, pos: at(target, 0.06, 0.06, -0.36), lens: 55, bokeh: 1.8 };
    }
    case 'twoShotCalm': {
      // Rise over the front so the partners set flat on the floor read, presenters either side
      const target = at(C, 0.15, 0.04, 0);
      return { target, pos: at(target, 0.74 - 0.05 * u, 0.5 + 0.04 * u, -0.04 + 0.08 * u), lens: 38, bokeh: 0.6 };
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
