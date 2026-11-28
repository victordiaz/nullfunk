import { useSyncExternalStore } from 'react';
import * as THREE from 'three';
import { sceneData } from './sceneData';

/**
 * The narrated tour: Victor and Imanol explain the NF-01 while the camera moves slowly
 * between wide shots, the speaker and details of the radio. One timeline drives the
 * presenters' animations (Hologram), the camera (CameraRig) and the subtitles (App).
 */

export type Role = 'A' | 'B';
/** Animation beats (Meshy library clips, matched by name in Hologram). */
export type Beat = 'wave' | 'chat' | 'passionate' | 'raised' | 'open' | 'rightOpen' | 'listen' | 'agree' | 'shrug' | 'idle';
export type CamMove = 'wide' | 'twoShot' | 'closeA' | 'closeB' | 'dial' | 'display' | 'orbit' | 'low';

export interface Line {
  speaker: Role | 'both';
  text: string;
  secs: number;
  /** what each presenter does (A = Victor, B = Imanol) */
  A: Beat;
  B: Beat;
  /** who points at the radio during the line */
  present?: Role;
  cam: CamMove;
}

export const SPEAKERS: Record<Role | 'both', string> = { A: 'Victor', B: 'Imanol', both: 'Victor & Imanol' };

/** Where the presenters stand, relative to the radio (m along its long axis / behind it). */
export const SPOTS: Record<Role, { along: number; across: number }> = {
  A: { along: 0.2, across: -0.02 },
  B: { along: -0.2, across: -0.02 },
};

export const NARRATION: Line[] = [
  { speaker: 'both', text: 'Hi! We’re Victor and Imanol — and this is the NF-01.', secs: 5.5, A: 'wave', B: 'wave', cam: 'wide' },
  {
    speaker: 'B',
    text: 'The airwaves are dead. The radio plays on. NULLFUNK is a radio that makes its own music.',
    secs: 8,
    A: 'listen',
    B: 'open',
    present: 'B',
    cam: 'closeB',
  },
  {
    speaker: 'A',
    text: 'No stream, no cloud: every beat is synthesized live, on the device, by an endless procedural engine written in pure Rust.',
    secs: 9,
    A: 'passionate',
    B: 'agree',
    cam: 'closeA',
  },
  {
    speaker: 'B',
    text: 'Turn the dial to tune between stations — Berlin techno, dub, ambient, jazz — each one generated on the fly.',
    secs: 8.5,
    A: 'listen',
    B: 'rightOpen',
    present: 'B',
    cam: 'dial',
  },
  {
    speaker: 'A',
    text: 'The DJ is a tiny language model fine-tuned with Distil Labs. It runs fully offline and steers tempo, key, filters and tape wear in real time.',
    secs: 10,
    A: 'raised',
    B: 'listen',
    present: 'A',
    cam: 'orbit',
  },
  {
    speaker: 'B',
    text: 'It only speaks JSON, and the engine clamps every value — so a confused model can never break the sound.',
    secs: 8,
    A: 'agree',
    B: 'chat',
    cam: 'twoShot',
  },
  {
    speaker: 'A',
    text: 'Static, tape hiss, a slow filter sweep: the radio DSP gives every station that post-apocalyptic broadcast feel.',
    secs: 8.5,
    A: 'open',
    B: 'listen',
    present: 'A',
    cam: 'display',
  },
  {
    speaker: 'B',
    text: 'When there is a connection, Tavily researches music theory and Gemini can teach — but none of it is needed to play.',
    secs: 9,
    A: 'agree',
    B: 'passionate',
    cam: 'closeB',
  },
  {
    speaker: 'A',
    text: 'Security-checked with Aikido, built by techno-oligarchs at BIG BERLIN HACK.',
    secs: 7,
    A: 'chat',
    B: 'listen',
    cam: 'low',
  },
  { speaker: 'both', text: 'No signal? No problem. The radio plays on.', secs: 6, A: 'shrug', B: 'wave', cam: 'wide' },
];

export const TOUR_SECS = NARRATION.reduce((s, l) => s + l.secs, 0);

export function lineAt(t: number) {
  let x = ((t % TOUR_SECS) + TOUR_SECS) % TOUR_SECS;
  for (let i = 0; i < NARRATION.length; i++) {
    if (x < NARRATION[i].secs) return { index: i, line: NARRATION[i], local: x };
    x -= NARRATION[i].secs;
  }
  return { index: 0, line: NARRATION[0], local: 0 };
}

// ── shared state: tour clock + on/off ─────────────────────────────────────────
export const tour = {
  active: true,
  /** seconds since the tour (re)started; advanced by CameraRig every frame */
  now: 0,
  /** set to restart the timeline on the next frame */
  restart: true,
  /** depth-of-field focus point while the tour drives the camera */
  focus: new THREE.Vector3(),
};
const listeners = new Set<() => void>();
export function setTourActive(on: boolean) {
  tour.active = on;
  if (on) tour.restart = true;
  listeners.forEach((l) => l());
}
export function useTourActive() {
  return useSyncExternalStore(
    (l) => {
      listeners.add(l);
      return () => listeners.delete(l);
    },
    () => tour.active,
  );
}

// ── camera moves (three.js space, built from where the radio stands) ─────────
const radio = sceneData.radio;
const yaw = THREE.MathUtils.degToRad(radio.yawDeg);
const C = new THREE.Vector3(...radio.position);
const UP = new THREE.Vector3(0, 1, 0);
const FRONT = new THREE.Vector3(Math.sin(yaw), 0, Math.cos(yaw)); // radio's local +Z
const SIDE = new THREE.Vector3(Math.cos(yaw), 0, -Math.sin(yaw)); // along the radio (knob end +)

export function spotPosition(role: Role) {
  const s = SPOTS[role];
  return C.clone().addScaledVector(SIDE, s.along).addScaledVector(FRONT, -s.across);
}

export interface CamPose {
  pos: THREE.Vector3;
  target: THREE.Vector3;
  lens: number;
}

const at = (base: THREE.Vector3, f: number, u: number, s: number) =>
  base.clone().addScaledVector(FRONT, f).addScaledVector(UP, u).addScaledVector(SIDE, s);

/** Camera pose for a move at progress u (0..1 through its line): slow drifts, never cuts. */
export function camPose(move: CamMove, u: number): CamPose {
  switch (move) {
    case 'wide': {
      const target = at(C, 0, 0.08, 0);
      return { target, pos: at(target, 0.8 - 0.12 * u, 0.24 - 0.04 * u, 0.06 - 0.12 * u), lens: 35 };
    }
    case 'twoShot': {
      const target = at(C, 0, 0.09, 0);
      return { target, pos: at(target, 0.56, 0.12, -0.12 + 0.24 * u), lens: 40 };
    }
    case 'closeA':
    case 'closeB': {
      const role: Role = move === 'closeA' ? 'A' : 'B';
      const head = spotPosition(role).addScaledVector(UP, 0.11);
      const toCentre = -Math.sign(SPOTS[role].along); // camera slightly toward the radio side
      return {
        target: head,
        pos: at(head, 0.36, 0.035 + 0.015 * u, toCentre * (0.12 + 0.04 * u)),
        lens: 50,
      };
    }
    case 'dial': {
      const target = at(C, 0, 0.045, 0.055);
      return { target, pos: at(target, 0.2, 0.16 - 0.02 * u, 0.05 - 0.1 * u), lens: 45 };
    }
    case 'display': {
      const target = at(C, -0.02, 0.045, -0.03);
      return { target, pos: at(target, 0.18, 0.13, -0.05 + 0.1 * u), lens: 45 };
    }
    case 'orbit': {
      const target = at(C, 0, 0.08, 0);
      const a = -0.55 + 1.1 * u;
      const dir = FRONT.clone().applyAxisAngle(UP, a);
      return { target, pos: target.clone().addScaledVector(dir, 0.6).addScaledVector(UP, 0.2), lens: 38 };
    }
    case 'low': {
      const target = at(C, 0, 0.07, 0);
      return { target, pos: at(target, 0.5 - 0.05 * u, 0.0 + 0.05 * u, 0.16), lens: 40 };
    }
  }
}

const ease = (t: number) => (t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2);
const BLEND_SECS = 2.4;

/** Camera at tour time t: each line's move, eased in from where the previous one ended. */
export function tourCamera(t: number): CamPose {
  const { index, line, local } = lineAt(t);
  const prev = NARRATION[(index - 1 + NARRATION.length) % NARRATION.length];
  const cur = camPose(line.cam, local / line.secs);
  const from = camPose(prev.cam, 1);
  const k = ease(Math.min(1, local / BLEND_SECS));
  return {
    pos: from.pos.lerp(cur.pos, k),
    target: from.target.lerp(cur.target, k),
    lens: THREE.MathUtils.lerp(from.lens, cur.lens, k),
  };
}
