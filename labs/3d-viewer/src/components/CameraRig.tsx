import { useEffect, useRef, type ComponentRef } from 'react';
import { useFrame, useThree } from '@react-three/fiber';
import { OrbitControls } from '@react-three/drei';
import * as THREE from 'three';

type OrbitControlsImpl = ComponentRef<typeof OrbitControls>;
import type { Shot } from '../sceneData';

const SENSOR_WIDTH = 36; // mm, Blender default

/** Horizontal field of view (radians) for a focal length on Blender's 36 mm sensor. */
export const horizontalFov = (lens: number) => 2 * Math.atan(SENSOR_WIDTH / 2 / lens);

interface Anim {
  t: number;
  fromPos: THREE.Vector3;
  fromTarget: THREE.Vector3;
  fromHfov: number;
}

const ease = (t: number) => (t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2);

/**
 * Orbit controls plus animated moves between the Blender camera presets.
 * The horizontal FOV is kept equal to Blender's, whatever the canvas aspect,
 * so framing matches the Cycles renders.
 */
export function CameraRig({ shot }: { shot: Shot }) {
  const camera = useThree((s) => s.camera) as THREE.PerspectiveCamera;
  const size = useThree((s) => s.size);
  const controls = useRef<OrbitControlsImpl>(null);
  const anim = useRef<Anim | null>(null);
  const hfov = useRef(horizontalFov(shot.lens));
  const first = useRef(true);

  const applyFov = () => {
    const aspect = size.width / size.height;
    camera.fov = THREE.MathUtils.radToDeg(2 * Math.atan(Math.tan(hfov.current / 2) / aspect));
    camera.updateProjectionMatrix();
  };

  useEffect(applyFov, [size.width, size.height]); // eslint-disable-line react-hooks/exhaustive-deps

  useEffect(() => {
    const c = controls.current;
    if (!c) return;
    if (first.current) {
      first.current = false;
      camera.position.set(...shot.position);
      c.target.set(...shot.target);
      hfov.current = horizontalFov(shot.lens);
      applyFov();
      c.update();
      return;
    }
    anim.current = {
      t: 0,
      fromPos: camera.position.clone(),
      fromTarget: c.target.clone(),
      fromHfov: hfov.current,
    };
  }, [shot]); // eslint-disable-line react-hooks/exhaustive-deps

  useFrame((_, dt) => {
    const a = anim.current;
    const c = controls.current;
    if (!a || !c) return;
    a.t = Math.min(1, a.t + dt / 1.1);
    const k = ease(a.t);
    camera.position.lerpVectors(a.fromPos, new THREE.Vector3(...shot.position), k);
    c.target.lerpVectors(a.fromTarget, new THREE.Vector3(...shot.target), k);
    hfov.current = THREE.MathUtils.lerp(a.fromHfov, horizontalFov(shot.lens), k);
    applyFov();
    c.update();
    if (a.t >= 1) anim.current = null;
  });

  return (
    <OrbitControls
      ref={controls}
      makeDefault
      enableDamping
      dampingFactor={0.08}
      minDistance={0.08}
      maxDistance={2.5}
      zoomSpeed={0.6}
      rotateSpeed={0.6}
    />
  );
}
