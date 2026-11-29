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
  | 'victorMedium'
  | 'chassisSweep'
  | 'twoShotCalm'
  | 'heroLow'
  | 'pullbackWide'
  | 'outroHold';

export type OverlayKind = 'intro' | 'json' | 'partners' | 'outro';
export type MusicCue = 'off' | 'bed' | 'swell' | 'fade';

export interface Line {
  id: string;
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
    speaker: 'none',
    text: '',
    secs: 4.6,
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
    speaker: 'A',
    text: 'Meet the NF-01. A standalone radio that never needs a signal, because it composes its own music.',
    secs: 7.8,
    A: 'open',
    B: 'listen',
    present: 'A',
    cam: 'heroGlide',
    audio: 'audio/narration/line-01.mp3',
    music: 'off',
    bokeh: 1.0,
  },
  {
    id: '02',
    speaker: 'B',
    text: 'No cloud, no streaming, no pre-recorded loops. Every note is synthesized live on the device by an endless audio engine written in pure Rust.',
    secs: 10.2,
    A: 'agree',
    B: 'passionate',
    present: 'B',
    cam: 'imanolMedium',
    audio: 'audio/narration/line-02.mp3',
    music: 'off',
    bokeh: 1.7,
  },
  {
    id: '03',
    speaker: 'A',
    text: 'Turn the dial to explore twenty-eight genres — from Berlin techno and dub to bossa nova and late-night ambient — all generated in real time.',
    secs: 10.4,
    A: 'rightOpen',
    B: 'listen',
    present: 'A',
    cam: 'dialMacro',
    audio: 'audio/narration/line-03.mp3',
    sfx: 'audio/sfx/dial-tune.mp3',
    music: 'off',
    bokeh: 2.1,
  },
  {
    id: '04',
    speaker: 'B',
    text: 'Inside is a tiny language model fine-tuned with Distil Labs. Give it a mood, like salty green, and it directs the entire synthesizer offline.',
    secs: 10.5,
    A: 'listen',
    B: 'raised',
    present: 'B',
    cam: 'displayMacro',
    audio: 'audio/narration/line-04.mp3',
    sfx: 'audio/sfx/holo-chime.mp3',
    overlay: 'json',
    music: 'bed',
    bokeh: 1.9,
  },
  {
    id: '05',
    speaker: 'A',
    text: 'It emits a strict sixteen-field JSON directive — tempo, key, filter sweep, tape wear — and our Rust engine clamps every value so the sound stays musical.',
    secs: 13.4,
    A: 'chat',
    B: 'agree',
    present: 'A',
    cam: 'victorMedium',
    audio: 'audio/narration/line-05.mp3',
    overlay: 'json',
    music: 'bed',
    bokeh: 1.6,
  },
  {
    id: '06',
    speaker: 'B',
    text: 'Warm analog static, vinyl crackle, and a custom OLED display give every frequency that tactile, post-apocalyptic broadcast feel.',
    secs: 9.6,
    A: 'listen',
    B: 'open',
    present: 'B',
    cam: 'chassisSweep',
    audio: 'audio/narration/line-06.mp3',
    music: 'bed',
    bokeh: 1.8,
  },
  {
    id: '07',
    speaker: 'A',
    text: 'Built with our hackathon partners: Distil Labs for on-device intelligence, Gemini as the teacher model, Tavily for music research, F13 for generative visuals, and Aikido for security.',
    secs: 14.7,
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
    speaker: 'B',
    text: 'From your laptop to an Android phone in your pocket, the entire stack runs completely offline.',
    secs: 5.8,
    A: 'agree',
    B: 'passionate',
    cam: 'heroLow',
    audio: 'audio/narration/line-08.mp3',
    music: 'bed',
    bokeh: 1.5,
  },
  {
    id: '09',
    speaker: 'A',
    text: 'The airwaves are dead. The radio plays on. This is NULLFUNK NF-01.',
    secs: 6.0,
    A: 'wave',
    B: 'wave',
    cam: 'pullbackWide',
    audio: 'audio/narration/line-09.mp3',
    music: 'swell',
    bokeh: 0.9,
  },
  {
    id: 'outro',
    speaker: 'none',
    text: '',
    secs: 5.5,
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
      // Classic product wide push-in, low horizon
      const target = at(C, 0, 0.05, 0);
      return { target, pos: at(target, 0.95 - 0.1 * u, 0.32 - 0.02 * u, -0.05 + 0.1 * u), lens: 45, bokeh: 1.0 };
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
      // Left-third framing of the screen so the right-side JSON card sits in negative space
      const target = at(C, 0.022, 0.043, -0.01);
      return { target, pos: at(target, 0.33 - 0.02 * u, 0.26, -0.07 + 0.04 * u), lens: 58, bokeh: 1.9 };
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
      // Composed symmetrical two-shot with breathing room above for the partner strip
      const target = at(C, 0, 0.11, 0);
      return { target, pos: at(target, 0.85 - 0.05 * u, 0.2, -0.05 + 0.1 * u), lens: 46, bokeh: 1.1 };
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
