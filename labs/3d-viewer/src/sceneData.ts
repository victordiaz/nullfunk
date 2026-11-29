// Scene metadata exported from Blender by the bake/export script
// (see README → "Regenerating the assets"). Coordinates are already
// converted to three.js space (Y up): blender (x, y, z) → three (x, z, -y).
import * as THREE from 'three';
import data from './sceneData.json';
import { makeExtraShots } from './extraShots';

export type Vec3 = [number, number, number];

export interface Shot {
  /** Blender camera name without the "Cam_" prefix. */
  id: string;
  label: string;
  position: Vec3;
  target: Vec3;
  /** World-space point the depth of field focuses on. */
  focus: Vec3;
  /** Focal length in mm on a 36 mm sensor (Blender "sensor fit: auto", landscape → horizontal). */
  lens: number;
  fstop: number;
  /** Cycles render of the same framing, relative to public/. */
  reference?: string;
  /** True when the shot was re-framed for the hero placement of the radio. */
  reframed?: boolean;
}

export interface RadioPlacement {
  /** Centre of the radio's base on the table, yaw about +Y, size (w, h, d) in metres. */
  position: Vec3;
  yawDeg: number;
  size: Vec3;
}

export interface SceneData {
  /** Blender view exposure, in stops (applied as a linear 2^exposure). */
  exposure: number;
  render: { width: number; height: number };
  model: string;
  environment: string;
  shots: Shot[];
  /** Where the radio stands in the viewer (see `radioMove`). */
  radio: RadioPlacement;
}

const exported = data as SceneData;

/** Where the radio was when the lighting was baked: its meshes are exported there. */
export const bakedRadio: RadioPlacement = exported.radio;

/**
 * Where the viewer shows it: centred on the table top (Room_TableTop spans x −0.3…1.0,
 * z −0.55…0.25, top at y 0.75), square to the table's long edge, front toward the room (+Z).
 * The baked lighting still belongs to `bakedRadio` until the scene is re-baked.
 */
const radio: RadioPlacement = { ...bakedRadio, position: [0.35, 0.75, -0.15], yawDeg: 0 };

/** Rigid move from the baked radio placement to the viewer one (radio meshes, camera presets). */
export const radioMove = new THREE.Matrix4()
  .makeTranslation(...radio.position)
  .multiply(new THREE.Matrix4().makeRotationY(THREE.MathUtils.degToRad(radio.yawDeg - bakedRadio.yawDeg)))
  .multiply(new THREE.Matrix4().makeTranslation(-bakedRadio.position[0], -bakedRadio.position[1], -bakedRadio.position[2]));

const move = (p: Vec3): Vec3 => new THREE.Vector3(...p).applyMatrix4(radioMove).toArray() as Vec3;

// Blender camera presets keep their framing of the radio
const shots = exported.shots.map((s) => {
  const moved = { ...s, position: move(s.position), target: move(s.target), focus: move(s.focus) };
  // straight-down view: offset a hair toward the radio's front so it reads square on screen
  // (looking exactly down, the orbit camera's screen orientation is otherwise arbitrary)
  if (s.id === 'topdown') {
    const yaw = THREE.MathUtils.degToRad(radio.yawDeg);
    moved.position = [moved.target[0] + Math.sin(yaw) * 0.01, moved.position[1], moved.target[2] + Math.cos(yaw) * 0.01];
  }
  return moved;
});

export const sceneData: SceneData = { ...exported, radio, shots: [...shots, ...makeExtraShots(radio)] };
export const exposureScale = Math.pow(2, sceneData.exposure);
