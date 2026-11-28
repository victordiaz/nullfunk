import { useEffect, useRef, type ComponentRef } from 'react';
import { useFrame, useThree } from '@react-three/fiber';
import { OrbitControls } from '@react-three/drei';
import * as THREE from 'three';

type OrbitControlsImpl = ComponentRef<typeof OrbitControls>;
import type { Shot } from '../sceneData';
import { tour, tourCamera } from '../tour';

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
export function CameraRig({ shot, tourActive }: { shot: Shot; tourActive: boolean }) {
  const camera = useThree((s) => s.camera) as THREE.PerspectiveCamera;
  const size = useThree((s) => s.size);
  const controls = useRef<OrbitControlsImpl>(null);
  const anim = useRef<Anim | null>(null);
  const hfov = useRef(horizontalFov(shot.lens));
  const first = useRef(true);
  const tourStart = useRef(0);
  const entry = useRef<Anim | null>(null);

  const applyFov = () => {
    const aspect = size.width / size.height;
    camera.fov = THREE.MathUtils.radToDeg(2 * Math.atan(Math.tan(hfov.current / 2) / aspect));
    camera.updateProjectionMatrix();
  };

  useEffect(applyFov, [size.width, size.height]); // eslint-disable-line react-hooks/exhaustive-deps

  useEffect(() => {
    const c = controls.current;
    if (!c || tourActive) return;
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
  }, [shot, tourActive]); // eslint-disable-line react-hooks/exhaustive-deps

  useFrame(({ clock }, dt) => {
    const c = controls.current;
    // tour clock (keeps running when the tour is off: the presenters follow it too)
    if (tour.restart) {
      tour.restart = false;
      tourStart.current = clock.elapsedTime;
      entry.current = { t: 0, fromPos: camera.position.clone(), fromTarget: c ? c.target.clone() : new THREE.Vector3(), fromHfov: hfov.current };
    }
    tour.now = clock.elapsedTime - tourStart.current;

    // tour: the narration drives the camera, eased in from wherever it was
    if (tourActive && c) {
      const p = tourCamera(tour.now);
      let h = horizontalFov(p.lens);
      const e = entry.current;
      if (e && e.t < 1) {
        e.t = Math.min(1, e.t + dt / 2.5);
        const k = ease(e.t);
        p.pos.lerpVectors(e.fromPos, p.pos, k);
        p.target.lerpVectors(e.fromTarget, p.target, k);
        h = THREE.MathUtils.lerp(e.fromHfov, h, k);
      }
      camera.position.copy(p.pos);
      c.target.copy(p.target);
      tour.focus.copy(p.target);
      hfov.current = h;
      applyFov();
      c.update();
      anim.current = null;
      first.current = false;
      return;
    }

    const a = anim.current;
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
      enabled={!tourActive}
      enableDamping
      dampingFactor={0.08}
      minDistance={0.08}
      maxDistance={2.5}
      zoomSpeed={0.6}
      rotateSpeed={0.6}
    />
  );
}
