import * as THREE from 'three';
import type { RadioPlacement, Shot, Vec3 } from './sceneData';

/**
 * Camera presets defined in the viewer (not exported from Blender), e.g. for
 * features that only exist here. Coordinates are three.js space (Y up),
 * computed from where the radio stands.
 */
export function makeExtraShots(radio: RadioPlacement): Shot[] {
  const yaw = THREE.MathUtils.degToRad(radio.yawDeg);
  const front = new THREE.Vector3(Math.sin(yaw), 0, Math.cos(yaw)); // radio's local +Z
  const target = new THREE.Vector3(...radio.position).add(new THREE.Vector3(0, 0.08, 0));
  // in front of the radio and a little above, framing it with a presenter at each end
  const position = target.clone().addScaledVector(front, 0.62).add(new THREE.Vector3(0, 0.2, 0));
  const v = (p: THREE.Vector3) => p.toArray() as Vec3;
  return [
    {
      id: 'presenter',
      label: 'Presenters',
      position: v(position),
      target: v(target),
      focus: v(target),
      lens: 40,
      fstop: 8,
    },
  ];
}
