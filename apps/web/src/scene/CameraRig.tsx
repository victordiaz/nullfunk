import { useEffect, useRef, type ComponentRef } from 'react';
import { useFrame, useThree } from '@react-three/fiber';
import { OrbitControls } from '@react-three/drei';
import * as THREE from 'three';

type OrbitControlsImpl = ComponentRef<typeof OrbitControls>;
import type { Shot } from './sceneData';
import { TOUR_SECS, tour, tourCamera } from '../film/tour';

const SENSOR_WIDTH = 36; // mm, Blender default

export const horizontalFov = (lens: number) => 2 * Math.atan(SENSOR_WIDTH / 2 / lens);

interface Anim {
  t: number;
  fromPos: THREE.Vector3;
  fromTarget: THREE.Vector3;
  fromHfov: number;
}

const ease = (t: number) => (t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2);

export function CameraRig({ shot, tourActive }: { shot: Shot; tourActive: boolean }) {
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

  useFrame((_, rawDt) => {
    const dt = Math.min(rawDt, 0.1);
    const c = controls.current;

    if (tour.restart) {
      tour.restart = false;
      tour.now = 0;
    }

    // Advance the film clock only when started and unpaused
    if (tourActive) {
      if (tour.started && !tour.paused) {
        tour.now = Math.min(TOUR_SECS - 0.001, tour.now + dt);
      }
      if (c) {
        // When waiting on the launch title screen, gently drift the opening macro frame
        const p = tourCamera(tour.now);
        camera.position.copy(p.pos);
        c.target.copy(p.target);
        tour.focus.copy(p.target);
        tour.bokeh = p.bokeh;
        hfov.current = horizontalFov(p.lens);
        applyFov();
        c.update();
        anim.current = null;
        first.current = false;
      }
      return;
    }

    // Free orbit / preset shot mode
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
