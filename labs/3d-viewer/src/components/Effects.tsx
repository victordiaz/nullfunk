import { use, useMemo } from 'react';
import { useThree } from '@react-three/fiber';
import { Bloom, DepthOfField, EffectComposer } from '@react-three/postprocessing';
import * as THREE from 'three';
import type { Shot } from '../sceneData';
import { loadViewTransform } from './ViewTransform';
import { tour } from '../tour';

const COC = 0.00003; // circle of confusion for a 36 mm sensor, in metres

const asset = (p: string) => `${import.meta.env.BASE_URL}${p}`;
// Loaded once; `use()` suspends until it's ready (inside the Canvas Suspense).
const viewTransformPromise = loadViewTransform(
  asset('scene/view_transform_lut.bin'),
  asset('scene/view_transform_lut.json'),
);

interface EffectsProps {
  shot: Shot;
  depthOfField: boolean;
  glow: boolean;
  /** the narrated tour drives the camera: focus follows its subject */
  tourActive?: boolean;
}

/**
 * Post stack matching the Cycles renders: depth of field derived from the
 * Blender camera's f-stop, optional display glow, and Blender's own view
 * transform (AgX) applied through a LUT exported from Blender.
 */
export function Effects({ shot, depthOfField, glow, tourActive = false }: EffectsProps) {
  const camera = useThree((s) => s.camera);
  const viewTransform = use(viewTransformPromise);
  const focus = useMemo(() => new THREE.Vector3(...shot.focus), [shot]);

  // Thin-lens depth of field for the preset's distance, lens and f-stop.
  const { range, bokeh } = useMemo(() => {
    const d = new THREE.Vector3(...shot.position).distanceTo(focus);
    const f = shot.lens / 1000;
    const total = (2 * shot.fstop * COC * d * d) / (f * f);
    const aperture = shot.lens / shot.fstop; // mm
    // Kept modest: large bokeh kernels turn fine bright detail into visible discs.
    return { range: Math.max(total, 0.01), bokeh: THREE.MathUtils.clamp(aperture / 9, 0.4, 3.2) };
  }, [shot, focus]);

  return (
    <EffectComposer multisampling={4} camera={camera}>
      {/* tour: focus on its moving subject (tour.focus is updated in place every frame) */}
      <DepthOfField
        target={tourActive ? tour.focus : focus}
        worldFocusRange={tourActive ? 0.35 : range}
        bokehScale={depthOfField ? (tourActive ? 1.4 : bokeh) : 0}
      />
      <Bloom mipmapBlur luminanceThreshold={1.6} luminanceSmoothing={0.2} intensity={glow ? 0.55 : 0} radius={0.6} />
      <primitive object={viewTransform} dispose={null} />
    </EffectComposer>
  );
}
