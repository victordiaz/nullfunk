// Scene metadata exported from Blender by the bake/export script
// (see README → "Regenerating the assets"). Coordinates are already
// converted to three.js space (Y up): blender (x, y, z) → three (x, z, -y).
import data from './sceneData.json';
import { extraShots } from './extraShots';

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

export interface SceneData {
  /** Blender view exposure, in stops (applied as a linear 2^exposure). */
  exposure: number;
  render: { width: number; height: number };
  model: string;
  environment: string;
  shots: Shot[];
  /** Where the radio sits (hero placement): centre on the table, yaw about +Y, size (w, h, d) in metres. */
  radio: { position: Vec3; yawDeg: number; size: Vec3 };
}

const exported = data as SceneData;
export const sceneData: SceneData = { ...exported, shots: [...exported.shots, ...extraShots] };
export const exposureScale = Math.pow(2, sceneData.exposure);
