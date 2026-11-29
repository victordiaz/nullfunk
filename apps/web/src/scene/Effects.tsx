import { use, useMemo, useRef } from 'react';
import { useFrame, useThree } from '@react-three/fiber';
import type { DepthOfFieldEffect } from 'postprocessing';
import { Bloom, DepthOfField, EffectComposer, Vignette } from '@react-three/postprocessing';
import * as THREE from 'three';
import type { Shot } from './sceneData';
import { loadViewTransform } from './ViewTransform';
import { tour } from '../film/tour';

const COC = 0.00003;

const viewTransformPromise = loadViewTransform();

interface EffectsProps {
  shot: Shot;
  depthOfField: boolean;
  glow: boolean;
  tourActive?: boolean;
}

export function Effects({ shot, depthOfField, glow, tourActive = false }: EffectsProps) {
  const camera = useThree((s) => s.camera);
  const viewTransform = use(viewTransformPromise);
  const focus = useMemo(() => new THREE.Vector3(...shot.focus), [shot]);

  const { range, bokeh } = useMemo(() => {
    const d = new THREE.Vector3(...shot.position).distanceTo(focus);
    const f = shot.lens / 1000;
    const total = (2 * shot.fstop * COC * d * d) / (f * f);
    const aperture = shot.lens / shot.fstop;
    return { range: Math.max(total, 0.01), bokeh: THREE.MathUtils.clamp(aperture / 9, 0.4, 3.2) };
  }, [shot, focus]);

  // the film changes blur per shot: push tour.bokeh into the effect every frame
  // (the prop is only read when the effect is created)
  const dof = useRef<DepthOfFieldEffect>(null);
  useFrame(() => {
    if (!dof.current) return;
    dof.current.bokehScale = depthOfField ? (tourActive ? tour.bokeh : bokeh) : 0;
  });

  return (
    <EffectComposer multisampling={4} camera={camera}>
      <DepthOfField
        ref={dof}
        target={tourActive ? tour.focus : focus}
        worldFocusRange={tourActive ? 0.28 : range}
        bokehScale={depthOfField ? (tourActive ? tour.bokeh : bokeh) : 0}
      />
      <Bloom
        mipmapBlur
        luminanceThreshold={1.25}
        luminanceSmoothing={0.25}
        intensity={glow || tourActive ? 0.42 : 0}
        radius={0.58}
      />
      <Vignette eskil={false} offset={0.24} darkness={tourActive ? 0.56 : 0.28} />
      <primitive object={viewTransform} dispose={null} />
    </EffectComposer>
  );
}
