import { Suspense, useEffect, useMemo } from 'react';
import { Canvas } from '@react-three/fiber';
import { ContactShadows, Environment, useProgress } from '@react-three/drei';
import { useControls } from 'leva';
import * as THREE from 'three';
import { RectAreaLightUniformsLib } from 'three/examples/jsm/lights/RectAreaLightUniformsLib.js';
import { Radio } from './Radio';
import { Hologram } from './Hologram';
import { CameraRig } from './CameraRig';
import { Effects } from './Effects';
import { exposureScale, sceneData, type Shot } from '../sceneData';
import { setSceneReady } from '../tour';

RectAreaLightUniformsLib.init();

const asset = (p: string) => `${import.meta.env.BASE_URL}${p}`;
const BACKGROUND = '#0d0f13';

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

/**
 * Real-time copy of the Blender studio rig (nf01_scene.blend), in three.js space
 * (blender x, y, z → three x, z, −y):
 * - key softbox on the camera's right, casting the soft shadow to the left,
 * - a large reflection card behind the device so the brushed top reads silver,
 * - a cool rim from behind-left, a dim fill, and the studio HDRI for reflections.
 */
function StudioLights() {
  const [rx, ry, rz] = sceneData.radio.position;
  const s = useControls('Studio', {
    key: { value: 3.2, min: 0, max: 10, step: 0.05 },
    reflectionCard: { value: 2.4, min: 0, max: 10, step: 0.05, label: 'reflection card' },
    rim: { value: 1.1, min: 0, max: 5, step: 0.05 },
    fill: { value: 0.18, min: 0, max: 2, step: 0.01 },
    environment: { value: 0.45, min: 0, max: 2, step: 0.01 },
    contactShadow: { value: 0.8, min: 0, max: 1, step: 0.01, label: 'contact shadow' },
  });
  const card = useMemo(() => {
    const l = new THREE.RectAreaLight('#fff8f0', 1, 3.0, 1.6);
    l.position.set(rx + 1.0, ry + 1.85, rz - 1.2);
    l.lookAt(rx, ry + 0.03, rz);
    return l;
  }, [rx, ry, rz]);
  card.intensity = s.reflectionCard * exposureScale;
  return (
    <>
      <Environment files={asset(sceneData.environment)} environmentIntensity={s.environment * exposureScale} />
      <directionalLight
        position={[rx + 1.0, ry + 0.72, rz + 0.34]}
        intensity={s.key * exposureScale}
        color="#fff3e6"
        castShadow
        shadow-mapSize={[2048, 2048]}
        shadow-bias={-0.0002}
        shadow-normalBias={0.01}
        shadow-radius={6}
        shadow-camera-left={-0.5}
        shadow-camera-right={0.5}
        shadow-camera-top={0.5}
        shadow-camera-bottom={-0.5}
        shadow-camera-near={0.1}
        shadow-camera-far={3}
      />
      <directionalLight position={[rx - 0.4, ry + 0.35, rz - 0.9]} intensity={s.rim * exposureScale} color="#cfe0ff" />
      <hemisphereLight args={['#c9d4e6', '#0b0d10', s.fill * exposureScale]} />
      <primitive object={card} />
      <ContactShadows position={[rx, ry + 0.0006, rz]} scale={0.9} resolution={1024} blur={2.4} far={0.1} opacity={s.contactShadow} frames={1} />
    </>
  );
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
        flat /* Blender's AgX view transform is applied in the post stack */
        shadows="soft"
        dpr={[1, 2]}
        gl={{ antialias: false, powerPreference: 'high-performance' }}
        camera={{ position: shot.position, fov: 40, near: 0.01, far: 40 }}
      >
        <color attach="background" args={[BACKGROUND]} />
        {/* fade the edges of the tiled floor into the studio background */}
        <fog attach="fog" args={[BACKGROUND, 1.6, 3.4]} />
        <Suspense fallback={null}>
          <StudioLights />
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
