import { useEffect, useMemo, useRef } from 'react';
import { useFrame, useThree } from '@react-three/fiber';
import { useAnimations, useGLTF } from '@react-three/drei';
import { folder, levaStore, useControls } from 'leva';
import * as THREE from 'three';
import { clone as cloneSkinned } from 'three/examples/jsm/utils/SkeletonUtils.js';
import { sceneData } from './sceneData';
import { lineAt, SPOTS, tour, type Beat, type Role } from '../film/tour';

/**
 * A scaled-down holographic presenter standing next to the radio.
 *
 * Model: Quaternius "Universal Animation Library" mannequin (CC0), see
 * public/models/LICENSE-mannequin-quaternius-CC0.txt. It plays a talking idle;
 * on top of that, the arm nearest the radio is aimed at the device so the
 * figure "presents" it wherever the radio sits.
 */

// presenter figures:
// - victor & imanol: Meshy AI models (~10k triangles, base-colour texture) rigged by Meshy on a
//   Mixamo skeleton with 10 talking/listening clips from its animation library
//   (labs/3d-model/characters/rig_meshy_character.py → tools/meshy3d.py animate)
// - imanol-meshy is the Mixamo-rigged Meshy download of Imanol (2 clips)
const MODELS = {
  victor: `${import.meta.env.BASE_URL}models/victor.glb`,
  'imanol-meshy': `${import.meta.env.BASE_URL}models/imanol-meshy.glb`,
  imanol: `${import.meta.env.BASE_URL}models/imanol.glb`,
} as const;

const PROCEDURAL_IDLE = 'Procedural Idle';

// ── "Explain" mode: a scripted two-person explanation of the radio ───────────
// Victor (A) and Imanol (B) follow the narration in src/tour.ts: the speaker talks with
// gestures and presents the radio, the listener turns to them, listens and agrees. Clips come
// from Meshy's animation library (tools/meshy3d.py animate), matched by name.
const EXPLAIN = 'Explain (auto)';
const BEAT_CLIPS: Record<Beat, string> = {
  wave: 'bigwavehello',
  chat: 'standandchat',
  passionate: 'talkpassionately',
  raised: 'talkwithlefthandraised',
  open: 'talkwithhandsopen',
  rightOpen: 'talkwithrighthandopen',
  listen: 'listeninggesture',
  agree: 'agreegesture',
  shrug: 'shrug',
  idle: 'idle',
};
const LISTENING: Beat[] = ['listen', 'agree', 'idle'];
/**
 * Motion-capture clips carry the actor's floor position (Meshy's wave/chat clips stand up to
 * 0.5 m off centre, others drift): keep each presenter on its puck by removing the hips'
 * horizontal offset and drift (start→end trend), keeping its sway and vertical motion.
 */
function pinRootMotion(clips: THREE.AnimationClip[], scene: THREE.Object3D) {
  for (const clip of clips) {
    if (clip.userData?.pinned) continue;
    clip.userData = { ...clip.userData, pinned: true };
    for (const track of clip.tracks) {
      if (!/hips\.position$/i.test(track.name)) continue;
      const v = track.values;
      const n = v.length / 3;
      if (n < 2) continue;
      const bone = scene.getObjectByName(track.name.replace(/\.position$/, ''));
      const rest = bone ? bone.position : new THREE.Vector3();
      const restArr = [rest.x, rest.y, rest.z];
      // the vertical axis is the one carrying the hip height (largest mean magnitude)
      const mean = [0, 1, 2].map((a) => Math.abs(Array.from({ length: n }, (_, i) => v[i * 3 + a]).reduce((s, x) => s + x, 0) / n));
      const up = mean.indexOf(Math.max(...mean));
      for (const a of [0, 1, 2]) {
        if (a === up) continue;
        const a0 = v[a];
        const a1 = v[(n - 1) * 3 + a];
        for (let i = 0; i < n; i++) v[i * 3 + a] += restArr[a] - (a0 + ((a1 - a0) * i) / (n - 1));
      }
    }
  }
}

/** 'Armature|Talk_with_Hands_Open|baselayer' → 'talkwithhandsopen' */
const clipKey = (name: string) =>
  name.toLowerCase().replace(/[^a-z0-9]/g, '').replace(/^armature/, '').replace(/baselayer$/, '');
function findClip(clips: THREE.AnimationClip[], key: string) {
  return clips.find((c) => clipKey(c.name) === key) ?? clips.find((c) => clipKey(c.name).includes(key));
}

// ── hologram shader (works on skinned meshes, blends model color + holo tint) ──
const vertexShader = /* glsl */ `
  #include <common>
  #include <skinning_pars_vertex>
  uniform float uTime;
  uniform float uGlitch;
  varying vec2 vUv;
  varying vec3 vNormalV;
  varying vec3 vViewPos;
  varying vec3 vWorldPos;

  float hash11(float n) { return fract(sin(n) * 43758.5453123); }

  void main() {
    vUv = uv;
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
  uniform vec3 uBaseColor;
  uniform sampler2D uMap;
  uniform float uHasMap;
  uniform float uColorMix;
  uniform float uTime;
  uniform float uIntensity;
  uniform float uFlicker;
  uniform float uScanSpeed;
  uniform float uScanDensity;
  uniform float uBaseY;
  uniform float uHeight;
  // look variations (0 = off … 1 = full)
  uniform float uMono;      // monochrome: luminance tinted by uColor
  uniform float uEdge;      // edge-only: keep the fresnel rim, ghost the body
  uniform float uSlices;    // horizontal slices with gaps (stacked contour look)
  uniform float uDots;      // screen-space halftone dots sized by brightness
  uniform vec3 uAccent;     // colour of the sweep band (the one accent)
  uniform float uAccentAmt;
  varying vec2 vUv;
  varying vec3 vNormalV;
  varying vec3 vViewPos;
  varying vec3 vWorldPos;

  float hash11(float n) { return fract(sin(n) * 43758.5453123); }

  void main() {
    vec3 n = normalize(vNormalV);
    vec3 v = normalize(vViewPos);
    float ndotv = abs(dot(n, v));
    // tight silhouette rim so cyan glow frames the figure without washing out front colors
    float fresnel = pow(1.0 - ndotv, 3.0);

    float h = clamp((vWorldPos.y - uBaseY) / uHeight, 0.0, 1.0);
    float scan = 0.72 + 0.28 * sin((vWorldPos.y * uScanDensity - uTime * uScanSpeed) * 6.28318);
    // a brighter band sweeping up the body
    float sweep = 1.0 - smoothstep(0.0, 0.05, abs(fract(uTime * 0.18) - h));
    float flick = 1.0 - uFlicker * (0.45 * step(0.93, hash11(floor(uTime * 20.0))) + 0.08 * sin(uTime * 53.0));
    float footFade = smoothstep(0.0, 0.08, h); // dissolve into the projector at the feet

    // sample original model color (texture and/or material base color)
    vec3 modelCol = uBaseColor;
    if (uHasMap > 0.5) {
      modelCol *= texture2D(uMap, vUv).rgb;
    }
    // gentle saturation boost + view-aligned shading so skin, clothes & folds read vividly
    float luma = dot(modelCol, vec3(0.299, 0.587, 0.114));
    modelCol = mix(vec3(luma), modelCol, 1.25);
    float shade = 0.65 + 0.45 * ndotv;

    // blend rich model colors with hologram tint, plus crisp cyan rim & scan sweep
    vec3 monoHolo = uColor * (0.35 + 1.1 * fresnel);
    vec3 coloredBody = modelCol * shade;
    vec3 bodyCol = mix(monoHolo, coloredBody, uColorMix);
    // subtle holo tint on the body + bright fresnel edge + sweeping scanline highlight
    vec3 holoRim = uColor * (fresnel * 0.85 + sweep * 0.45);
    float boost = mix(uIntensity * 0.65, 0.72 + 0.18 * uIntensity, uColorMix);
    vec3 col = (bodyCol * scan + holoRim) * boost * flick;

    float alpha = clamp(((0.68 + 0.28 * fresnel) * scan + sweep * 0.25) * flick * footFade, 0.0, 0.94);

    // ── look variations ──
    float lum = dot(col, vec3(0.299, 0.587, 0.114));
    col = mix(col, uColor * lum * 1.5, uMono);
    alpha *= mix(1.0, 0.06 + 0.94 * smoothstep(0.25, 0.8, fresnel + sweep * 0.6), uEdge);
    alpha *= mix(1.0, step(0.5, fract((vWorldPos.y - uBaseY) / uHeight * 70.0)), uSlices);
    vec2 cell = fract(gl_FragCoord.xy / 4.0) - 0.5;
    float dotR = 0.1 + 0.42 * clamp(lum * 1.3 + fresnel, 0.0, 1.0);
    alpha *= mix(1.0, step(length(cell), dotR), uDots);
    col = mix(col, uAccent * (1.2 + uIntensity * 0.3), sweep * uAccentAmt);
    gl_FragColor = vec4(col, alpha);
  }
`;

function makeHoloMaterial(sourceMat?: THREE.Material | THREE.Material[]) {
  const src = Array.isArray(sourceMat) ? sourceMat[0] : sourceMat;
  const std = src as THREE.MeshStandardMaterial | undefined;
  const map = std?.map ?? null;
  const baseColor = std?.color ? std.color.clone() : new THREE.Color('#ffffff');

  return new THREE.ShaderMaterial({
    vertexShader,
    fragmentShader,
    uniforms: {
      uColor: { value: new THREE.Color('#5ef2ff') },
      uBaseColor: { value: baseColor },
      uMap: { value: map },
      uHasMap: { value: map ? 1 : 0 },
      uColorMix: { value: 0.85 },
      uTime: { value: 0 },
      uIntensity: { value: 2.2 },
      uFlicker: { value: 0.6 },
      uScanSpeed: { value: 1.2 },
      uScanDensity: { value: 220 },
      uGlitch: { value: 1 },
      uBaseY: { value: 0 },
      uHeight: { value: 0.18 },
      uMono: { value: 0 },
      uEdge: { value: 0 },
      uSlices: { value: 0 },
      uDots: { value: 0 },
      uAccent: { value: new THREE.Color('#ff6b2c') },
      uAccentAmt: { value: 0 },
    },
    transparent: true,
    depthWrite: true,
    blending: THREE.NormalBlending,
    side: THREE.FrontSide,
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
    // soft light pool only: brightest just outside the disc, fading out
    float pool = pow(max(0.0, 1.0 - d), 2.2) * 0.22 * (0.94 + 0.06 * sin(uTime * 2.0));
    gl_FragColor = vec4(uColor * pool * uIntensity, 1.0);
  }
`;

const RIG_SCHEMAS = [
  // Rigify / Quaternius
  {
    L: ['DEF-upper_arm.L', 'DEF-forearm.L', 'DEF-hand.L'],
    R: ['DEF-upper_arm.R', 'DEF-forearm.R', 'DEF-hand.R'],
    spine: 'DEF-spine.001',
    chest: 'DEF-spine.002',
    head: 'DEF-head',
  },
  // Mixamo (Meshy AI)
  {
    L: ['mixamorig:LeftArm', 'mixamorig:LeftForeArm', 'mixamorig:LeftHand'],
    R: ['mixamorig:RightArm', 'mixamorig:RightForeArm', 'mixamorig:RightHand'],
    spine: 'mixamorig:Spine1',
    chest: 'mixamorig:Spine2',
    head: 'mixamorig:Head',
  },
  // Mixamo names without prefix
  {
    L: ['LeftArm', 'LeftForeArm', 'LeftHand'],
    R: ['RightArm', 'RightForeArm', 'RightHand'],
    spine: 'Spine1',
    chest: 'Spine2',
    head: 'Head',
  },
] as const;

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

type FigureName = keyof typeof MODELS;

interface PresenterSlot {
  /** debug-panel folder name */
  label: string;
  figure: FigureName;
  /** position along the radio's long axis (m, + = knob end) and across it (+ = behind) */
  along: number;
  across: number;
  /** 0..1: where in the idle clip this presenter starts, so the two don't move in lockstep */
  phase: number;
  /** part in the Explain script */
  role: Role;
}

/**
 * The presenters standing on the studio floor: Victor and Imanol at the two ends of the NF-01.
 */
const PRESENTERS: PresenterSlot[] = [
  { label: 'Presenter · Victor', figure: 'victor', ...SPOTS.A, phase: 0, role: 'A' },
  { label: 'Presenter · Imanol', figure: 'imanol', ...SPOTS.B, phase: 0.45, role: 'B' },
];

/** One hologram look: tint, how much of the model's own colour shows, and the variation effects. */
interface HoloLook {
  color: string;
  colorMix: number;
  intensity: number;
  flicker: number;
  scanDensity: number;
  beam: boolean;
  particles: boolean;
  mono: number;
  edge: number;
  slices: number;
  dots: number;
  /** sweep band in the accent colour (0..1) */
  accent: number;
}

/** Hologram looks for Victor & Imanol. "Custom" uses the sliders below. */
export const HOLO_LOOKS: Record<string, HoloLook> = {
  // the original: the model's colours under a cyan hologram
  Classic: { color: '#5ef2ff', colorMix: 0.85, intensity: 2.2, flicker: 0.6, scanDensity: 220, beam: true, particles: true, mono: 0, edge: 0, slices: 0, dots: 0, accent: 0 },
  // white monochrome, soft and clean; no particles; the sweep in signal orange
  'Mono Ghost': { color: '#f2efe9', colorMix: 0, intensity: 1.6, flicker: 0.2, scanDensity: 260, beam: true, particles: false, mono: 1, edge: 0.35, slices: 0, dots: 0, accent: 0.8 },
  // only the outline glows, in signal orange; the body almost transparent
  'Signal Wire': { color: '#ff6b2c', colorMix: 0, intensity: 2.6, flicker: 0.3, scanDensity: 320, beam: false, particles: false, mono: 1, edge: 1, slices: 0, dots: 0, accent: 0 },
  // printed dot-matrix figure in off-white, orange sweep
  Halftone: { color: '#f2efe9', colorMix: 0, intensity: 1.9, flicker: 0.15, scanDensity: 40, beam: false, particles: false, mono: 1, edge: 0, slices: 0, dots: 1, accent: 0.9 },
  // the figure built from stacked horizontal slices, like a CT scan; orange sweep
  'Slice Scan': { color: '#f2efe9', colorMix: 0, intensity: 1.8, flicker: 0.25, scanDensity: 40, beam: true, particles: false, mono: 1, edge: 0.15, slices: 1, dots: 0, accent: 1 },
  // the model's real colours, muted, with only an orange sweep (no cyan)
  'True Colour': { color: '#f2efe9', colorMix: 0.95, intensity: 1.5, flicker: 0.15, scanDensity: 300, beam: false, particles: false, mono: 0, edge: 0, slices: 0, dots: 0, accent: 0.7 },
};

/** Shared look of all hologram presenters. */
function useHoloStyle() {
  const { look } = useControls('Hologram', {
    look: { value: 'True Colour', options: [...Object.keys(HOLO_LOOKS), 'Custom'] },
  });
  const custom = useControls('Hologram', {
    enabled: true,
    color: '#5ef2ff',
    colorMix: { value: 0.85, min: 0, max: 1, step: 0.01, label: 'model color' },
    intensity: { value: 2.2, min: 0, max: 6, step: 0.1 },
    height: { value: 0.22, min: 0.08, max: 0.4, step: 0.005, label: 'height (m)' },
    effects: folder({
      flicker: { value: 0.6, min: 0, max: 1, step: 0.01 },
      glitch: true,
      scanSpeed: { value: 1.2, min: 0, max: 5, step: 0.1 },
      scanDensity: { value: 220, min: 40, max: 600, step: 10 },
      beam: true,
      particles: true,
    }),
  });
  const preset = HOLO_LOOKS[look];
  const fx = preset ?? { mono: 0, edge: 0, slices: 0, dots: 0, accent: 0 };
  return {
    ...custom,
    ...(preset ? { color: preset.color, colorMix: preset.colorMix, intensity: preset.intensity, flicker: preset.flicker, scanDensity: preset.scanDensity, beam: preset.beam, particles: preset.particles } : {}),
    mono: fx.mono,
    edge: fx.edge,
    slices: fx.slices,
    dots: fx.dots,
    accent: fx.accent,
  };
}

export function Hologram() {
  return (
    <>
      {PRESENTERS.map((slot) => (
        <HologramPresenter key={slot.label} slot={slot} />
      ))}
    </>
  );
}

function HologramPresenter({ slot }: { slot: PresenterSlot }) {
  const { figure: figureName } = useControls(slot.label, {
    figure: { value: slot.figure, options: Object.keys(MODELS) as FigureName[] },
  });
  const gltf = useGLTF(MODELS[figureName]);
  const canExplain = useMemo(() => {
    const ok = !!findClip(gltf.animations, BEAT_CLIPS.open);
    if (ok) pinRootMotion(gltf.animations, gltf.scene);
    return ok;
  }, [gltf]);
  const clipNames = useMemo(
    () => [...(canExplain ? [EXPLAIN] : []), PROCEDURAL_IDLE, ...gltf.animations.map((a) => a.name)],
    [gltf, canExplain],
  );
  const defaultClip = canExplain
    ? EXPLAIN
    : clipNames.includes('Idle_Talking_Loop')
      ? 'Idle_Talking_Loop'
      : PROCEDURAL_IDLE;

  const { animation } = useControls(
    slot.label,
    {
      animation: { value: defaultClip, options: clipNames },
    },
    [figureName, clipNames, defaultClip],
  );

  const style = useHoloStyle();
  const placement = useControls(slot.label, {
    show: true,
    present: { value: true, label: 'present radio' },
    armWeight: { value: 0.85, min: 0, max: 1, step: 0.01, label: 'arm weight' },
    along: { value: slot.along, min: -0.4, max: 0.4, step: 0.005, label: 'along radio (m)' },
    across: { value: slot.across, min: -0.3, max: 0.3, step: 0.005, label: 'across radio (m)' },
    turn: { value: 0.6, min: 0, max: 1, step: 0.01, label: 'face radio ↔ camera' },
  });
  const c = { ...style, ...placement, enabled: style.enabled && placement.show };

  // independent copy of the skinned model
  const figure = useMemo(() => cloneSkinned(gltf.scene) as THREE.Object3D, [gltf]);
  const root = useRef<THREE.Group>(null);
  const { actions, mixer } = useAnimations(gltf.animations, root);

  // capture initial rest pose so Procedural Idle can cleanly reset bones each frame
  const restPose = useMemo(() => {
    const map = new Map<THREE.Bone, THREE.Quaternion>();
    figure.traverse((o) => {
      if ((o as THREE.Bone).isBone) {
        map.set(o as THREE.Bone, o.quaternion.clone());
      }
    });
    return map;
  }, [figure]);

  // apply a hologram material to every mesh (preserving each mesh's texture/color); measure skinned bounds once
  const { baseHeight, holoMaterials } = useMemo(() => {
    figure.updateMatrixWorld(true);
    const box = new THREE.Box3();
    const mats: THREE.ShaderMaterial[] = [];
    figure.traverse((o) => {
      const m = o as THREE.SkinnedMesh;
      if (m.isMesh) {
        // stash the original material so React StrictMode re-runs still see the mesh's texture & color
        const orig: THREE.Material | THREE.Material[] = (m.userData.origMaterial ??= m.material);
        if (Array.isArray(orig)) {
          const cloned = orig.map((sub) => {
            const hm = makeHoloMaterial(sub);
            mats.push(hm);
            return hm;
          });
          m.material = cloned;
        } else {
          const hm = makeHoloMaterial(orig);
          mats.push(hm);
          m.material = hm;
        }
        m.frustumCulled = false;
        if (m.isSkinnedMesh) {
          m.skeleton.update();
          m.computeBoundingBox();
          if (m.boundingBox) {
            box.union(m.boundingBox.clone().applyMatrix4(m.matrixWorld));
          }
        } else {
          box.expandByObject(m);
        }
      }
    });
    return { baseHeight: box.isEmpty() ? 1.8 : box.max.y - box.min.y || 1.8, holoMaterials: mats };
  }, [figure]);

  useEffect(() => () => holoMaterials.forEach((m) => m.dispose()), [holoMaterials]);
  const liveMats = useRef<THREE.ShaderMaterial[] | null>(null);
  useEffect(() => {
    liveMats.current = null;
  }, [figure, holoMaterials]);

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

  // Explain mode state: current beat, smoothed presenting weight and facing
  const explain = useRef<{ beat: Beat | null; present: number; yaw: number | null }>({ beat: null, present: 0, yaw: null });
  const otherPos = useMemo(() => {
    const other = PRESENTERS.find((s) => s !== slot) ?? slot;
    const local = new THREE.Vector3(other.along, 0, -other.across).applyAxisAngle(new THREE.Vector3(0, 1, 0), yaw);
    return radioPos.clone().add(local).setY(tableY);
  }, [slot, yaw, radioPos, tableY]);

  useEffect(() => {
    const name = animation as string;
    explain.current.beat = null;
    if (name === EXPLAIN) return; // driven per frame by the script
    explain.current.yaw = null;
    if (name === PROCEDURAL_IDLE) {
      mixer.stopAllAction();
      return;
    }
    const a = actions[name];
    Object.values(actions).forEach((x) => x?.fadeOut(0.3));
    a?.reset().fadeIn(0.3).play();
    if (a) a.time = slot.phase * a.getClip().duration;
  }, [actions, mixer, animation, figure, slot.phase]);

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
  // base: outline ring only
  const baseMats = useMemo(
    () => ({ ring: new THREE.MeshBasicMaterial({ color: '#ffffff', transparent: true, toneMapped: false }) }),
    [],
  );
  useEffect(() => () => baseMats.ring.dispose(), [baseMats]);

  const pointsMat = useMemo(
    () =>
      new THREE.PointsMaterial({ size: 0.0016, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending }),
    [],
  );

  const bones = useMemo(() => {
    // GLTFLoader sanitizes node names (e.g. 'DEF-upper_arm.L' → 'DEF-upper_armL', 'mixamorig:LeftArm' → 'mixamorigLeftArm')
    const find = (n: string) => figure.getObjectByName(THREE.PropertyBinding.sanitizeNodeName(n)) as THREE.Bone | undefined;
    const schema = RIG_SCHEMAS.find((s) => find(s.L[0]) || find(s.R[0])) ?? RIG_SCHEMAS[0];
    return {
      L: schema.L.map(find),
      R: schema.R.map(find),
      spine: find(schema.spine),
      chest: find(schema.chest),
      head: find(schema.head),
    };
  }, [figure]);

  useFrame((state, dt) => {
    const t = state.clock.elapsedTime;
    const scale = c.height / baseHeight;
    const g = root.current;
    if (!g) return;
    g.position.copy(pos);
    g.scale.setScalar(scale);

    // Explain mode: play this presenter's beat of the script
    const explaining = animation === EXPLAIN;
    const step = explaining ? lineAt(tour.now).line : null;
    const beat = step ? step[slot.role] : null;
    if (beat && beat !== explain.current.beat) {
      explain.current.beat = beat;
      const clip = findClip(gltf.animations, BEAT_CLIPS[beat]);
      const next = clip ? actions[clip.name] : null;
      Object.values(actions).forEach((x) => x !== next && x?.fadeOut(0.6));
      next?.reset().fadeIn(0.6).play();
    }
    const listening = beat ? LISTENING.includes(beat) : false;
    const wantPresent = explaining ? (step?.present === slot.role ? 1 : 0) : c.present ? 1 : 0;
    explain.current.present = THREE.MathUtils.damp(explain.current.present, wantPresent, 2.5, dt);

    // facing (the rig's front is +Z): a blend of the camera and the radio; while listening in
    // Explain mode, turn toward the other presenter
    const toCam = camera.position.clone().sub(pos).setY(0).normalize();
    const toRadio = radioPos.clone().sub(pos).setY(0).normalize();
    const toOther = otherPos.clone().sub(pos).setY(0).normalize();
    const dir = (explaining && listening ? toOther.lerp(toCam, 0.3) : toRadio.lerp(toCam, c.turn)).normalize();
    const wantYaw = Math.atan2(dir.x, dir.z);
    if (explaining && explain.current.yaw !== null) {
      const diff = Math.atan2(Math.sin(wantYaw - explain.current.yaw), Math.cos(wantYaw - explain.current.yaw));
      explain.current.yaw += diff * (1 - Math.exp(-3 * dt));
    } else {
      explain.current.yaw = wantYaw;
    }
    g.rotation.set(0, explain.current.yaw, 0);
    g.updateMatrixWorld(true);

    // procedural idle: relax from T-pose + subtle breathing/sway when no idle clip is playing
    if (animation === PROCEDURAL_IDLE) {
      restPose.forEach((q, bone) => bone.quaternion.copy(q));
      const breath = Math.sin(t * 1.4);
      const sway = Math.sin(t * 0.7);
      if (bones.spine) {
        bones.spine.quaternion.multiply(new THREE.Quaternion().setFromEuler(new THREE.Euler(breath * 0.018, sway * 0.025, 0)));
      }
      if (bones.chest) {
        bones.chest.quaternion.multiply(new THREE.Quaternion().setFromEuler(new THREE.Euler(breath * 0.022, sway * 0.02, 0)));
      }
      if (bones.head) {
        bones.head.quaternion.multiply(
          new THREE.Quaternion().setFromEuler(new THREE.Euler(Math.sin(t * 1.4 + 0.6) * 0.025, Math.sin(t * 0.9) * 0.045, 0)),
        );
      }
      g.updateMatrixWorld(true);

      // drop arms from T-pose into a relaxed standing posture (radio-side arm is overridden below)
      const relaxArm = (arm: (THREE.Bone | undefined)[], sideSign: number) => {
        const [upper, fore] = arm;
        if (!upper || !fore) return;
        const elbowWorld = g.localToWorld(
          new THREE.Vector3(sideSign * 0.24 * baseHeight, (0.56 + breath * 0.008) * baseHeight, 0.03 * baseHeight),
        );
        const handWorld = g.localToWorld(
          new THREE.Vector3(sideSign * 0.20 * baseHeight, (0.43 + breath * 0.01) * baseHeight, 0.12 * baseHeight),
        );
        aimBone(upper, elbowWorld, 0.92);
        aimBone(fore, handWorld, 0.9);
      };
      relaxArm(bones.L, 1);
      relaxArm(bones.R, -1);
    }

    // present: aim the arm nearest the radio at a point above the radio
    const armWeight = c.armWeight * explain.current.present;
    if (armWeight > 0.01) {
      const target = radioPos.clone().add(new THREE.Vector3(0, c.height * 0.55, 0));
      const side = (b?: THREE.Bone) => (b ? b.getWorldPosition(new THREE.Vector3()).distanceTo(radioPos) : Infinity);
      const arm = side(bones.L[0]) < side(bones.R[0]) ? bones.L : bones.R;
      const [upper, fore] = arm;
      if (upper && fore) {
        // upper arm out and slightly raised, forearm extended toward the device, open palm
        const shoulderAim = target.clone().add(new THREE.Vector3(0, c.height * 0.1, 0));
        aimBone(upper, shoulderAim, armWeight);
        aimBone(fore, target, armWeight * 0.9);
      }
    }

    // uniforms: update the materials actually on the meshes (in dev, StrictMode runs the
    // material memo twice, so the memo's return value may not be what the figure wears)
    if (!liveMats.current) {
      const list: THREE.ShaderMaterial[] = [];
      figure.traverse((o) => {
        const m = o as THREE.Mesh;
        if (!m.isMesh) return;
        for (const mat of Array.isArray(m.material) ? m.material : [m.material]) {
          if ((mat as THREE.ShaderMaterial).uniforms?.uMono) list.push(mat as THREE.ShaderMaterial);
        }
      });
      liveMats.current = list;
    }
    const col = new THREE.Color(c.color);
    for (const mat of liveMats.current) {
      const u = mat.uniforms;
      u.uTime.value = t;
      u.uColor.value.copy(col);
      u.uColorMix.value = c.colorMix;
      u.uIntensity.value = c.intensity;
      u.uFlicker.value = c.flicker;
      u.uGlitch.value = c.glitch ? 1 : 0;
      u.uScanSpeed.value = c.scanSpeed;
      u.uScanDensity.value = c.scanDensity;
      u.uBaseY.value = tableY;
      u.uHeight.value = c.height;
      u.uMono.value = c.mono;
      u.uEdge.value = c.edge;
      u.uSlices.value = c.slices;
      u.uDots.value = c.dots;
      u.uAccentAmt.value = c.accent;
    }
    baseMats.ring.color.copy(col).multiplyScalar(0.7);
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
  const initScale = c.height / baseHeight;
  return (
    <group>
      {/* the figure (initialized at its real floor spot & scale so ContactShadows never captures unscaled feet at origin) */}
      <group ref={root} position={pos} scale={initScale}>
        <primitive object={figure} />
      </group>

      {/* base: just an outline ring on the floor */}
      <group position={pos}>
        <mesh position={[0, 0.0004, 0]} rotation={[-Math.PI / 2, 0, 0]} material={baseMats.ring}>
          <ringGeometry args={[discR * 0.985, discR, 128]} />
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

Object.values(MODELS).forEach((url) => useGLTF.preload(url));

// Dev-only: switch the hologram look from the console, e.g. __nf01holo('Halftone')
if (import.meta.env.DEV && typeof window !== 'undefined') {
  (window as unknown as { __nf01holo: (look: string) => void }).__nf01holo = (look) =>
    levaStore.setValueAtPath('Hologram.look', look, true);
}
