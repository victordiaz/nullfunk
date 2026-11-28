import { Suspense } from 'react';
import { Canvas } from '@react-three/fiber';
import { Environment, useProgress } from '@react-three/drei';
import { Radio } from './Radio';
import { Hologram } from './Hologram';
import { CameraRig } from './CameraRig';
import { Effects } from './Effects';
import { exposureScale, sceneData, type Shot } from '../sceneData';

const asset = (p: string) => `${import.meta.env.BASE_URL}${p}`;

/** Loading overlay, rendered in the DOM (outside the Canvas). */
function LoadingOverlay() {
  const { active, progress } = useProgress();
  if (!active) return null;
  return <div className="loader">Loading scene… {progress.toFixed(0)}%</div>;
}

interface ViewerProps {
  shot: Shot;
  depthOfField: boolean;
  glow: boolean;
  tourActive: boolean;
}

export function Viewer({ shot, depthOfField, glow, tourActive }: ViewerProps) {
  return (
    <>
      <Canvas
        flat /* no three.js tone mapping: Blender's view transform is applied in the post stack */
        dpr={[1, 2]}
        gl={{ antialias: false, powerPreference: 'high-performance' }}
        camera={{ position: shot.position, fov: 40, near: 0.01, far: 40 }}
      >
        <color attach="background" args={['#c9c6c1']} />
        <Suspense fallback={null}>
          {/* 360° HDR captured with Cycles from the radio's position (radio hidden):
              drives reflections and the light on the small un-baked parts. */}
          <Environment files={asset(sceneData.environment)} environmentIntensity={exposureScale} />
          <Radio url={asset(sceneData.model)} exposure={exposureScale} />
          <Hologram />
          <Effects shot={shot} depthOfField={depthOfField} glow={glow} tourActive={tourActive} />
        </Suspense>
        <CameraRig shot={shot} tourActive={tourActive} />
      </Canvas>
      <LoadingOverlay />
    </>
  );
}
