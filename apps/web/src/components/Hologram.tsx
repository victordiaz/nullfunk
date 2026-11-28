import { useEffect, useMemo, useRef } from 'react';
import { useFrame, useThree } from '@react-three/fiber';
import { useAnimations, useGLTF } from '@react-three/drei';
import { useControls, folder } from 'leva';
import * as THREE from 'three';
import { clone as cloneSkinned } from 'three/examples/jsm/utils/SkeletonUtils.js';
import { sceneData } from '../sceneData';

/**
 * A scaled-down holographic presenter standing next to the radio.
 *
 * Model: Quaternius "Universal Animation Library" mannequin (CC0), see
 * public/models/LICENSE-mannequin-quaternius-CC0.txt. It plays a talking idle;
 * on top of that, the arm nearest the radio is aimed at the device so the
 * figure "presents" it wherever the radio sits.
 */

const MODEL_URL = `${import.meta.env.BASE_URL}models/mannequin.glb`;

// ── hologram shader (works on skinned meshes) ───────────────────────────────
const vertexShader = /* glsl */ `
  #include <common>
  #include <skinning_pars_vertex>
  uniform float uTime;
  uniform float uGlitch;
  varying vec3 vNormalV;
  varying vec3 vViewPos;
  varying vec3 vWorldPos;

  float hash11(float n) { return fract(sin(n) * 43758.5453123); }

  void main() {
    #include <beginnormal_vertex>
    #include <skinbase_vertex>
    #include <skinnormal_vertex>
    #include <defaultnormal_vertex>
    #include <begin_vertex>
    #include <skinning_vertex>

    // occasional horizontal glitch slices
    vec4 wp = modelMatrix * vec4(transformed, 1.0);
    float slice = floor(wp.y * 140.0);
    float tick = floor(uTime * 12.0);
    float g = step(0.965, hash11(slice * 1.7 + tick * 3.1)) * uGlitch;
    wp.x += g * 0.004 * (hash11(slice + tick) - 0.5);

    vWorldPos = wp.xyz;
    vec4 mvPosition = viewMatrix * wp;
    vViewPos = -mvPosition.xyz;
    vNormalV = normalize(transformedNormal);
    gl_Position = projectionMatrix * mvPosition;
  }
`;

const fragmentShader = /* glsl */ `
  uniform vec3 uColor;
  uniform float uTime;
  uniform float uIntensity;
  uniform float uFlicker;
  uniform float uScanSpeed;
  uniform float uScanDensity;
  uniform float uBaseY;
  uniform float uHeight;
  varying vec3 vNormalV;
  varying vec3 vViewPos;
  varying vec3 vWorldPos;

  float hash11(float n) { return fract(sin(n) * 43758.5453123); }

  void main() {
    vec3 n = normalize(vNormalV);
    vec3 v = normalize(vViewPos);
    float fresnel = pow(1.0 - abs(dot(n, v)), 2.2);

    float h = clamp((vWorldPos.y - uBaseY) / uHeight, 0.0, 1.0);
    float scan = 0.55 + 0.45 * sin((vWorldPos.y * uScanDensity - uTime * uScanSpeed) * 6.28318);
    // a brighter band sweeping up the body
    float sweep = 1.0 - smoothstep(0.0, 0.06, abs(fract(uTime * 0.18) - h));
    float flick = 1.0 - uFlicker * (0.45 * step(0.93, hash11(floor(uTime * 20.0))) + 0.08 * sin(uTime * 53.0));

    float a = (0.16 + 1.25 * fresnel) * scan + sweep * 0.55;
    a *= flick;
    a *= smoothstep(0.0, 0.08, h); // dissolve into the projector at the feet
    gl_FragColor = vec4(uColor * a * uIntensity, 1.0);
  }
`;

function makeHoloMaterial() {
  return new THREE.ShaderMaterial({
    vertexShader,
    fragmentShader,
    uniforms: {
      uColor: { value: new THREE.Color('#5ef2ff') },
      uTime: { value: 0 },
      uIntensity: { value: 2.2 },
      uFlicker: { value: 0.6 },
      uScanSpeed: { value: 1.2 },
      uScanDensity: { value: 220 },
      uGlitch: { value: 1 },
      uBaseY: { value: 0 },
      uHeight: { value: 0.18 },
    },
    transparent: true,
    depthWrite: false,
    blending: THREE.AdditiveBlending,
    side: THREE.DoubleSide,
  });
}

// ── beam shader: vertical gradient on an open cone ───────────────────────────
const beamFragment = /* glsl */ `
  uniform vec3 uColor; uniform float uTime; uniform float uIntensity;
  varying vec2 vUv;
  varying float vDepth;
  void main() {
    // fade out when the camera is close, so close-ups aren't washed by the beam
    float fade = pow(1.0 - vUv.y, 2.0) * smoothstep(0.12, 0.35, vDepth);
    float rays = 0.75 + 0.25 * sin(vUv.x * 60.0 + uTime * 2.0);
    gl_FragColor = vec4(uColor * fade * rays * 0.22 * uIntensity, 1.0);
  }
`;
const beamVertex = /* glsl */ `
  varying vec2 vUv;
  varying float vDepth;
  void main() {
    vUv = uv;
    vec4 mv = modelViewMatrix * vec4(position, 1.0);
    vDepth = -mv.z;
    gl_Position = projectionMatrix * mv;
  }
`;
const glowFragment = /* glsl */ `
  uniform vec3 uColor; uniform float uIntensity; uniform float uTime;
  varying vec2 vUv;
  varying float vDepth;
  void main() {
    float d = length(vUv - 0.5) * 2.0;
    float ring = smoothstep(0.08, 0.0, abs(d - 0.62)) * (0.8 + 0.2 * sin(uTime * 3.0));
    float pool = pow(max(0.0, 1.0 - d), 2.5) * 0.35;
    gl_FragColor = vec4(uColor * (ring + pool) * uIntensity, 1.0);
  }
`;

const ARM_BONES = {
  L: ['DEF-upper_arm.L', 'DEF-forearm.L', 'DEF-hand.L'],
  R: ['DEF-upper_arm.R', 'DEF-forearm.R', 'DEF-hand.R'],
};

/** Rotate `bone` (in world space) so its +Y axis points at `target`, blended by `weight`. */
function aimBone(bone: THREE.Bone, target: THREE.Vector3, weight: number) {
  const p = new THREE.Vector3();
  const qW = new THREE.Quaternion();
  bone.getWorldPosition(p);
  bone.getWorldQuaternion(qW);
  const cur = new THREE.Vector3(0, 1, 0).applyQuaternion(qW);
  const want = target.clone().sub(p).normalize();
  const delta = new THREE.Quaternion().setFromUnitVectors(cur, want);
  const newW = delta.multiply(qW);
  const parentW = new THREE.Quaternion();
  bone.parent!.getWorldQuaternion(parentW);
  const local = parentW.invert().multiply(newW);
  bone.quaternion.slerp(local, weight);
  bone.updateMatrixWorld(true);
}

export function Hologram() {
  const gltf = useGLTF(MODEL_URL);
  const clipNames = useMemo(() => gltf.animations.map((a) => a.name), [gltf]);

  const c = useControls('Hologram', {
    enabled: true,
    color: '#5ef2ff',
    intensity: { value: 2.2, min: 0, max: 6, step: 0.1 },
    height: { value: 0.18, min: 0.08, max: 0.35, step: 0.005, label: 'height (m)' },
    animation: { value: 'Idle_Talking_Loop', options: clipNames },
    present: { value: true, label: 'present radio' },
    armWeight: { value: 0.85, min: 0, max: 1, step: 0.01, label: 'arm weight' },
    effects: folder({
      flicker: { value: 0.6, min: 0, max: 1, step: 0.01 },
      glitch: true,
      scanSpeed: { value: 1.2, min: 0, max: 5, step: 0.1 },
      scanDensity: { value: 220, min: 40, max: 600, step: 10 },
      beam: true,
      particles: true,
    }),
    placement: folder({
      along: { value: 0.23, min: -0.4, max: 0.4, step: 0.005, label: 'along radio (m)' },
      across: { value: 0, min: -0.3, max: 0.3, step: 0.005, label: 'across radio (m)' },
      turn: { value: 0.7, min: 0, max: 1, step: 0.01, label: 'face radio ↔ camera' },
    }),
  });

  // independent copy of the skinned model
  const figure = useMemo(() => cloneSkinned(gltf.scene) as THREE.Object3D, [gltf]);
  const material = useMemo(makeHoloMaterial, []);
  const root = useRef<THREE.Group>(null);
  const { actions } = useAnimations(gltf.animations, root);

  // apply the hologram material to every mesh; measure the model once
  const baseHeight = useMemo(() => {
    figure.traverse((o) => {
      const m = o as THREE.Mesh;
      if (m.isMesh) {
        m.material = material;
        m.frustumCulled = false;
      }
    });
    const box = new THREE.Box3().setFromObject(figure);
    return box.max.y - box.min.y || 1.8;
  }, [figure, material]);

  // placement relative to the radio (its local axes), facing between radio and camera
  const radio = sceneData.radio;
  const yaw = THREE.MathUtils.degToRad(radio.yawDeg);
  const radioPos = useMemo(() => new THREE.Vector3(...radio.position), [radio]);
  const tableY = radio.position[1];
  const pos = useMemo(() => {
    const local = new THREE.Vector3(c.along, 0, -c.across).applyAxisAngle(new THREE.Vector3(0, 1, 0), yaw);
    return radioPos.clone().add(local).setY(tableY);
  }, [c.along, c.across, yaw, radioPos, tableY]);

  const camera = useThree((s) => s.camera);

  useEffect(() => {
    const name = c.animation as string;
    const a = actions[name];
    Object.values(actions).forEach((x) => x?.fadeOut(0.3));
    a?.reset().fadeIn(0.3).play();
  }, [actions, c.animation]);

  // particles rising from the projector
  const particles = useMemo(() => {
    const n = 90;
    const g = new THREE.BufferGeometry();
    const p = new Float32Array(n * 3);
    const seed = new Float32Array(n);
    for (let i = 0; i < n; i++) {
      const r = Math.sqrt(Math.random()) * 0.03;
      const a = Math.random() * Math.PI * 2;
      p.set([Math.cos(a) * r, Math.random(), Math.sin(a) * r], i * 3);
      seed[i] = Math.random();
    }
    g.setAttribute('position', new THREE.BufferAttribute(p, 3));
    return { g, seed, base: p.slice() };
  }, []);

  const beamMat = useMemo(
    () =>
      new THREE.ShaderMaterial({
        vertexShader: beamVertex,
        fragmentShader: beamFragment,
        uniforms: { uColor: { value: new THREE.Color() }, uTime: { value: 0 }, uIntensity: { value: 1 } },
        transparent: true,
        depthWrite: false,
        blending: THREE.AdditiveBlending,
        side: THREE.DoubleSide,
      }),
    [],
  );
  const glowMat = useMemo(
    () =>
      new THREE.ShaderMaterial({
        vertexShader: beamVertex,
        fragmentShader: glowFragment,
        uniforms: { uColor: { value: new THREE.Color() }, uTime: { value: 0 }, uIntensity: { value: 1 } },
        transparent: true,
        depthWrite: false,
        blending: THREE.AdditiveBlending,
      }),
    [],
  );
  const pointsMat = useMemo(
    () =>
      new THREE.PointsMaterial({ size: 0.0016, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending }),
    [],
  );

  const bones = useMemo(() => {
    // GLTFLoader sanitizes node names (e.g. 'DEF-upper_arm.L' → 'DEF-upper_armL')
    const find = (n: string) => figure.getObjectByName(THREE.PropertyBinding.sanitizeNodeName(n)) as THREE.Bone | undefined;
    return { L: ARM_BONES.L.map(find), R: ARM_BONES.R.map(find) };
  }, [figure]);

  useFrame((state) => {
    const t = state.clock.elapsedTime;
    const scale = c.height / baseHeight;
    const g = root.current;
    if (!g) return;
    g.position.copy(pos);
    g.scale.setScalar(scale);

    // face a blend of the camera and the radio (the rig's front is +Z)
    const toCam = camera.position.clone().sub(pos).setY(0).normalize();
    const toRadio = radioPos.clone().sub(pos).setY(0).normalize();
    const dir = toRadio.lerp(toCam, c.turn).normalize();
    g.rotation.set(0, Math.atan2(dir.x, dir.z), 0);
    g.updateMatrixWorld(true);

    // present: aim the arm nearest the radio at a point above the radio
    if (c.present && c.armWeight > 0) {
      const target = radioPos.clone().add(new THREE.Vector3(0, c.height * 0.55, 0));
      const side = (b?: THREE.Bone) => (b ? b.getWorldPosition(new THREE.Vector3()).distanceTo(radioPos) : Infinity);
      const arm = side(bones.L[0]) < side(bones.R[0]) ? bones.L : bones.R;
      const [upper, fore] = arm;
      if (upper && fore) {
        // upper arm out and slightly raised, forearm extended toward the device, open palm
        const shoulderAim = target.clone().add(new THREE.Vector3(0, c.height * 0.1, 0));
        aimBone(upper, shoulderAim, c.armWeight);
        aimBone(fore, target, c.armWeight * 0.9);
      }
    }

    // uniforms
    const col = new THREE.Color(c.color);
    const u = material.uniforms;
    u.uTime.value = t;
    u.uColor.value.copy(col);
    u.uIntensity.value = c.intensity;
    u.uFlicker.value = c.flicker;
    u.uGlitch.value = c.glitch ? 1 : 0;
    u.uScanSpeed.value = c.scanSpeed;
    u.uScanDensity.value = c.scanDensity;
    u.uBaseY.value = tableY;
    u.uHeight.value = c.height;
    for (const m of [beamMat, glowMat]) {
      m.uniforms.uTime.value = t;
      m.uniforms.uColor.value.copy(col);
      m.uniforms.uIntensity.value = c.intensity / 2.2;
    }
    pointsMat.color.copy(col).multiplyScalar(c.intensity);

    // particles drift upward and wrap
    const arr = particles.g.attributes.position.array as Float32Array;
    for (let i = 0; i < particles.seed.length; i++) {
      const s = particles.seed[i];
      arr[i * 3 + 1] = ((particles.base[i * 3 + 1] + t * (0.08 + s * 0.12)) % 1) * c.height * 1.1;
      arr[i * 3] = particles.base[i * 3] + Math.sin(t * 2 + s * 20) * 0.002;
    }
    particles.g.attributes.position.needsUpdate = true;
  });

  if (!c.enabled) return null;

  const discR = 0.034;
  return (
    <group>
      {/* the figure (scaled/positioned every frame) */}
      <group ref={root}>
        <primitive object={figure} />
      </group>

      {/* projector puck on the table */}
      <group position={pos}>
        <mesh position={[0, 0.0025, 0]}>
          <cylinderGeometry args={[discR, discR * 1.06, 0.005, 64]} />
          <meshStandardMaterial color="#0c0d0e" roughness={0.35} metalness={0.6} />
        </mesh>
        <mesh position={[0, 0.0052, 0]} rotation={[-Math.PI / 2, 0, 0]} material={glowMat}>
          <planeGeometry args={[discR * 2.2, discR * 2.2]} />
        </mesh>
        {/* soft light pool on the table around the puck */}
        <mesh position={[0, 0.0003, 0]} rotation={[-Math.PI / 2, 0, 0]} material={glowMat} scale={1.5}>
          <planeGeometry args={[discR * 2.2, discR * 2.2]} />
        </mesh>
        {c.beam && (
          <mesh position={[0, 0.005 + (c.height * 1.15) / 2, 0]} material={beamMat}>
            <cylinderGeometry args={[discR * 1.25, discR * 0.85, c.height * 1.15, 48, 1, true]} />
          </mesh>
        )}
        {c.particles && <points geometry={particles.g} material={pointsMat} position={[0, 0.005, 0]} />}
      </group>
    </group>
  );
}

useGLTF.preload(MODEL_URL);
