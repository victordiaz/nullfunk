import { Suspense, useEffect } from 'react';
import { Canvas } from '@react-three/fiber';
import { Environment, useProgress } from '@react-three/drei';
import { Radio } from './Radio';
import { Hologram } from './Hologram';
import { CameraRig } from './CameraRig';
import { Effects } from './Effects';
import { exposureScale, sceneData, type Shot } from '../sceneData';
import { setSceneReady } from '../tour';

const asset = (p: string) => `${import.meta.env.BASE_URL}${p}`;

function SceneReadySignal() {
  useEffect(() => {
    setSceneReady(true);
    return () => setSceneReady(false);
  }, []);
  return null;
}

function LoadingOverlay() {
  const { active, progress } = useProgress();
  if (!active) return null;
  return <div className="loader">Loading NF-01 studio… {progress.toFixed(0)}%</div>;
}

interface ViewerProps {
  shot: Shot;
  depthOfField: boolean;
  glow: boolean;
  tourActive: boolean;
}

export function Viewer({ shot, depthOfField, glow, tourActive }: ViewerProps) {
  const [rx, ry, rz] = sceneData.radio.position;
  return (
    <>
      <Canvas
        flat /* Blender's AgX view transform is applied in the post stack */
        dpr={[1, 2]}
        gl={{ antialias: false, powerPreference: 'high-performance' }}
        camera={{ position: shot.position, fov: 40, near: 0.01, far: 40 }}
      >
        <color attach="background" args={['#0b0d0f']} />
        <Suspense fallback={null}>
          {/* 360° Cycles HDR environment + sculpted commercial key/rim accents */}
          <Environment files={asset(sceneData.environment)} environmentIntensity={exposureScale * 0.85} />
          <directionalLight
            position={[rx + 0.55, ry + 0.65, rz + 0.45]}
            intensity={1.05 * exposureScale}
            color="#fff0dd"
          />
          <directionalLight
            position={[rx - 0.6, ry + 0.5, rz - 0.45]}
            intensity={0.95 * exposureScale}
            color="#9fd7ff"
          />
          <pointLight
            position={[rx, ry + 0.16, rz + 0.22]}
            intensity={0.18 * exposureScale}
            distance={0.9}
            color="#ffe5c4"
          />
          <Radio url={asset(sceneData.model)} exposure={exposureScale} />
          <Hologram />
          <Effects shot={shot} depthOfField={depthOfField} glow={glow} tourActive={tourActive} />
          <SceneReadySignal />
        </Suspense>
        <CameraRig shot={shot} tourActive={tourActive} />
      </Canvas>
      <LoadingOverlay />
    </>
  );
}
