import { useEffect, useLayoutEffect, useMemo, useRef } from 'react';
import { useFrame, useThree, type ThreeEvent } from '@react-three/fiber';
import { useGLTF } from '@react-three/drei';
import { useControls } from 'leva';
import * as THREE from 'three';
import {
  drawScreen32,
  loadScreenFont,
  PALETTES,
  radio,
  SCREEN32_H,
  SCREEN32_W,
  setTransportState,
  type LiveGenre,
  type RadioControls,
} from '@nullfunk/screen';
import { sounds } from '../audio/sounds';
import { wasmAudio } from '../audio/wasmAudioEngine';
import { lineAt, tour } from '../film/tour';
import { radioMove } from './sceneData';

/** Genres on the six preset keys (Key_1 … Key_6). */
export const PRESET_GENRES: LiveGenre[] = ['berlin-techno', 'acid-house', 'dub-techno', 'synthwave', 'jazz', 'ambient'];

// ── film choreography: what the device does on its own during the film ──────
/** TUNE sweep during "turn the dial" (line-local seconds → MHz). */
const DIAL_SWEEP: [number, number][] = [
  [0, 94.2],
  [1.0, 94.2],
  [4.6, 101.7],
  [7.2, 89.8],
  [9.6, 97.1],
];
function sweepAt(t: number): number {
  for (let i = 1; i < DIAL_SWEEP.length; i++) {
    const [t1, f1] = DIAL_SWEEP[i];
    const [t0, f0] = DIAL_SWEEP[i - 1];
    if (t <= t1) {
      const u = THREE.MathUtils.smootherstep(t, t0, t1);
      return f0 + (f1 - f0) * u;
    }
  }
  return DIAL_SWEEP[DIAL_SWEEP.length - 1][1];
}
/** Keys pressed one after another over the faceplate macro (intro). */
function introKeyAt(t: number): number {
  const k = Math.floor((t - 0.9) / 0.5);
  const phase = t - 0.9 - k * 0.5;
  return k >= 0 && k < 6 && phase < 0.24 ? k : -1;
}

/** First touch of a control starts the Rust synth (browsers need a gesture); not during the film. */
function ensureAudio() {
  if (tour.active) return;
  const { phase } = wasmAudio.getState();
  if (phase === 'idle' || phase === 'ready' || phase === 'paused') void wasmAudio.unlockAndPlay();
}

interface RadioProps {
  url: string;
  /** Linear exposure multiplier (Blender's view exposure). */
  exposure: number;
}

/** Knob index (Blender object Knob0/Knob1) → control, and its number of detents. */
const KNOBS: { key: keyof RadioControls; detents: number }[] = [
  { key: 'tuner', detents: 205 }, // Knob0, chrome "TUNE": 0.1 MHz per detent
  { key: 'volume', detents: 24 }, // Knob1, black "VOLUME"
];
const SWEEP = THREE.MathUtils.degToRad(300);
const KEY_TRAVEL = 0.0028; // metres: the keys sit in wells, so they travel deeper than a tact switch
const UP = new THREE.Vector3(0, 1, 0);
const KEY_GLOW = new THREE.Color('#ffcf94');

type Control = { kind: 'knob'; index: number } | { kind: 'key'; index: number };

function controlOf(obj: THREE.Object3D | null): { node: THREE.Object3D; control: Control } | null {
  for (let o = obj; o; o = o.parent) {
    const k = /^Knob(\d)$/.exec(o.name);
    if (k && Number(k[1]) < KNOBS.length) return { node: o, control: { kind: 'knob', index: Number(k[1]) } };
    const b = /^Key_(\d)$/.exec(o.name);
    if (b) return { node: o, control: { kind: 'key', index: Number(b[1]) - 1 } };
  }
  return null;
}

const knobValue = (i: number) => radio.controls[KNOBS[i].key] as number;

function setKnobValue(i: number, v: number) {
  const key = KNOBS[i].key;
  radio.setControl(key, Math.min(1, Math.max(0, v)) as RadioControls[typeof key]);
}

interface KeyState {
  node: THREE.Object3D;
  base: THREE.Vector3;
  press: number;
  target: number;
  glow: number;
  material: THREE.MeshPhysicalMaterial;
  led: THREE.MeshStandardMaterial | null;
}

/**
 * The exported NF-01 scene plus everything live on the device:
 * - real-time PBR materials lit by the studio rig in Viewer (no bake),
 * - the 3:2 screen: the shared `@nullfunk/screen` layouts (picked in the synth overlay)
 *   drawn every frame from the radio store, which the Rust/WASM engine keeps live,
 * - a real-time glass cover over the screen,
 * - turnable knobs (TUNE, VOLUME) with detent clicks,
 * - six translucent preset keys that press into their wells, click, and glow from
 *   inside; the selected preset stays softly lit together with its LED dot.
 */
export function Radio({ url, exposure }: RadioProps) {
  const { scene } = useGLTF(url);
  // carry the device (not the floor) to the viewer placement; lift 2.5 mm for rubber feet pads
  useMemo(() => {
    if (scene.getObjectByName('RadioPlacement')) return;
    const holder = new THREE.Group();
    holder.name = 'RadioPlacement';
    radioMove.decompose(holder.position, holder.quaternion, holder.scale);
    const PAD_H = 0.0025;
    holder.position.y += PAD_H;
    for (const o of [...scene.children]) if (!o.name.startsWith('Room_')) holder.add(o);
    // four subtle matte-black rubber feet under the corners of Radio_Base
    const padGeo = new THREE.CylinderGeometry(0.009, 0.0095, PAD_H, 24);
    const padMat = new THREE.MeshStandardMaterial({ color: '#111214', roughness: 0.9, metalness: 0.0 });
    const padOffsets: [number, number][] = [
      [-0.125, -0.103],
      [0.125, -0.103],
      [0.125, 0.103],
      [-0.125, 0.103],
    ];
    padOffsets.forEach(([px, pz], idx) => {
      const pad = new THREE.Mesh(padGeo, padMat);
      pad.name = `RubberPad_${idx + 1}`;
      pad.position.set(px, -PAD_H / 2, pz);
      pad.castShadow = true;
      pad.receiveShadow = true;
      holder.add(pad);
    });
    scene.add(holder);
  }, [scene]);
  const display = useControls('Display', {
    brightness: { value: 1, min: 0.2, max: 2.5, step: 0.05 },
  });
  const keyLook = useControls('Keys', {
    glow: { value: '#ffcf94', label: 'glow colour' },
    idle: { value: 0.0, min: 0, max: 1, step: 0.01, label: 'idle glow' },
    selected: { value: 0.55, min: 0, max: 2, step: 0.01, label: 'selected glow' },
    pressed: { value: 1.8, min: 0, max: 4, step: 0.05, label: 'pressed glow' },
    transmission: { value: 0.35, min: 0, max: 1, step: 0.01 },
  });
  const orbit = useThree((s) => s.controls) as unknown as { enabled: boolean; enableZoom: boolean } | null;

  // ── screen canvas ──────────────────────────────────────────────────────
  const screen = useMemo(() => {
    const canvas = document.createElement('canvas');
    canvas.width = SCREEN32_W;
    canvas.height = SCREEN32_H;
    const ctx = canvas.getContext('2d')!;
    const texture = new THREE.CanvasTexture(canvas);
    texture.colorSpace = THREE.SRGBColorSpace;
    texture.anisotropy = 8;
    texture.flipY = false; // glTF UVs have their origin at the top-left
    return { ctx, texture };
  }, []);

  // ── find the moving parts once ────────────────────────────────────────
  const parts = useMemo(() => {
    const knobs: { node: THREE.Object3D; base: THREE.Quaternion }[] = [];
    const keys: KeyState[] = [];
    scene.traverse((o) => {
      const k = /^Knob(\d)$/.exec(o.name);
      if (k && Number(k[1]) < KNOBS.length) knobs[Number(k[1])] = { node: o, base: o.quaternion.clone() };
    });
    for (let i = 0; i < 6; i++) {
      const node = scene.getObjectByName(`Key_${i + 1}`) as THREE.Mesh | undefined;
      if (!node) continue;
      // frosted, translucent key cap that preserves baked Cycles wear/normal/AO and can glow from inside
      const prev = (Array.isArray(node.material) ? node.material[0] : node.material) as THREE.MeshStandardMaterial | undefined;
      const material = new THREE.MeshPhysicalMaterial({
        name: `KeyCap_${i + 1}`,
        color: prev?.map ? '#ffffff' : '#d4d4cf',
        map: prev?.map ?? null,
        roughness: prev?.roughnessMap ? 1.0 : 0.48,
        roughnessMap: prev?.roughnessMap ?? null,
        normalMap: prev?.normalMap ?? null,
        normalScale: prev?.normalScale ? prev.normalScale.clone() : new THREE.Vector2(1, 1),
        aoMap: prev?.aoMap ?? null,
        aoMapIntensity: 1.0,
        metalness: 0,
        transmission: 0.35,
        thickness: 0.008,
        ior: 1.49,
        attenuationColor: new THREE.Color('#fff1dc'),
        attenuationDistance: 0.02,
        sheen: 0.25,
        sheenRoughness: 0.6,
        emissive: KEY_GLOW.clone(),
        emissiveIntensity: 0,
      });
      node.material = material;
      const ledMesh = scene.getObjectByName(`Led_${i + 1}`) as THREE.Mesh | undefined;
      let led: THREE.MeshStandardMaterial | null = null;
      if (ledMesh) {
        led = new THREE.MeshStandardMaterial({ name: `Led_${i + 1}`, color: '#120c0a', roughness: 0.2, emissive: '#ff8a2a', emissiveIntensity: 0 });
        ledMesh.material = led;
      }
      keys[i] = { node, base: node.position.clone(), press: 0, target: 0, glow: 0, material, led };
    }
    return { knobs, keys };
  }, [scene]);

  // ── materials ─────────────────────────────────────────────────────────
  useLayoutEffect(() => {
    scene.traverse((obj) => {
      const mesh = obj as THREE.Mesh;
      if (!mesh.isMesh) return;
      const isFloor = mesh.name.startsWith('Room_');
      mesh.castShadow = !isFloor;
      mesh.receiveShadow = true;
      if (mesh.name === 'Radio_LiveScreen') {
        mesh.material = new THREE.MeshStandardMaterial({
          color: 0x000000,
          roughness: 0.35,
          emissive: 0xffffff,
          emissiveMap: screen.texture,
          emissiveIntensity: 2.2 * exposure,
          name: 'LiveScreenMaterial',
        });
        mesh.castShadow = false;
        return;
      }
      if (mesh.name === 'Radio_DisplayGlass') {
        mesh.material = new THREE.MeshPhysicalMaterial({
          color: '#0c1014',
          metalness: 0,
          roughness: 0.05,
          transparent: true,
          opacity: 0.14,
          reflectivity: 0.9,
          ior: 1.52,
          envMapIntensity: 0.55,
          depthWrite: false,
        });
        mesh.renderOrder = 2;
        mesh.castShadow = false;
        return;
      }
      const mats = Array.isArray(mesh.material) ? mesh.material : [mesh.material];
      for (const mat of mats) {
        const m = mat as THREE.MeshStandardMaterial;
        if (m.userData.prepared) continue;
        m.userData.prepared = true;
        if (m.map) m.map.anisotropy = 16;
        if (m.roughnessMap) m.roughnessMap.anisotropy = 16;
        if (m.metalnessMap) m.metalnessMap.anisotropy = 16;
        if (m.normalMap) m.normalMap.anisotropy = 16;
        if (m.aoMap) m.aoMap.anisotropy = 16;

        // Brushed aluminum body: crisp 4K baked grain + AO, balanced satin-metallic sheen (no over-gloss or n-gon tangent glitches)
        if (mesh.name === 'Radio_Body' && m.name === 'GLTF_Baked_Body') {
          m.color.set('#e2e6ec');
          m.metalness = 1.0;
          m.roughness = 0.62;
          m.envMapIntensity = 1.35;
          m.aoMapIntensity = 0.85;
        }

        // Architectural deep charcoal-black 8K tiled floor with dark seams, crisp text, and subtle satin sheen
        if (isFloor) {
          const floorPhys = new THREE.MeshPhysicalMaterial({
            name: m.name,
            color: new THREE.Color('#ffffff'),
            map: m.map,
            roughness: 0.42,
            roughnessMap: m.roughnessMap,
            metalness: 0.0,
            normalMap: m.normalMap,
            normalScale: new THREE.Vector2(0.04, 0.04),
            envMapIntensity: 0.28,
            specularIntensity: 0.42,
          });
          floorPhys.userData.prepared = true;
          mesh.material = floorPhys;
          return;
        }
      }
    });
  }, [scene, exposure, screen]);

  useEffect(() => {
    loadScreenFont().catch(() => undefined);
  }, []);

  useEffect(() => {
    scene.traverse((o) => {
      const m = (o as THREE.Mesh).material as THREE.MeshStandardMaterial | undefined;
      if (m?.name === 'LiveScreenMaterial') m.emissiveIntensity = 2.2 * exposure * display.brightness;
    });
  }, [scene, exposure, display.brightness]);

  useEffect(() => {
    for (const k of parts.keys) {
      if (!k) continue;
      k.material.emissive.set(keyLook.glow);
      k.material.transmission = keyLook.transmission;
    }
  }, [parts, keyLook.glow, keyLook.transmission]);

  // ── per frame: mock generator, screen, knob angles, key travel + glow ─
  const time = useRef(0);
  const film = useRef({ key: -1, tuned: 0, clicked: 0, directed: false });
  useFrame((_, dt) => {
    time.current += dt;

    // film choreography (keys light up in sequence, TUNE sweeps the dial)
    let filmKey = -1;
    let volumeWiggle = 0;
    const f = film.current;
    if (tour.active && tour.started) {
      const { index, line, local } = lineAt(tour.now);
      if (index === 0) f.directed = false;
      if (line.cam === 'introMacro') filmKey = introKeyAt(local);
      if (line.cam === 'dialMacro') {
        const mhz = Math.round(sweepAt(local) * 10) / 10;
        if (Math.abs(mhz - f.tuned) >= 0.1) {
          f.tuned = mhz;
          radio.tune(mhz);
          if (Math.abs(mhz - f.clicked) >= 0.3) {
            f.clicked = mhz;
            sounds.knobDetent(0.12);
          }
        }
        if (local > 7) volumeWiggle = 0.12 * Math.sin((local - 7) * 2.2) * Math.min(1, (local - 7) / 0.6);
      }
      // the JSON directive itself is applied by TourAudio during the 'demo2' beat
    }
    if (filmKey !== f.key) {
      if (filmKey >= 0) sounds.buttonDown();
      f.key = filmKey;
    }

    radio.tick(dt);
    const active = PRESET_GENRES.indexOf(radio.snapshot.current_genre);
    setTransportState(radio.transport);
    drawScreen32(
      screen.ctx,
      radio.snapshot,
      radio.controls,
      time.current,
      radio.layout,
      PALETTES[radio.palette],
      radio.world,
      radio.modelActivity,
    );
    screen.texture.needsUpdate = true;

    parts.knobs.forEach((k, i) => {
      if (!k) return;
      const angle = (knobValue(i) + (i === 1 ? volumeWiggle : 0) - 0.5) * SWEEP; // 0.5 → indicator at 12 o'clock
      k.node.quaternion.copy(k.base).multiply(new THREE.Quaternion().setFromAxisAngle(UP, -angle));
    });

    parts.keys.forEach((k, i) => {
      if (!k) return;
      const pressed = k.target > 0 || filmKey === i ? 1 : 0;
      k.press += (pressed - k.press) * Math.min(1, dt * 30);
      const up = UP.clone().applyQuaternion(k.node.quaternion);
      k.node.position.copy(k.base).addScaledVector(up, -KEY_TRAVEL * k.press);
      const want = pressed ? keyLook.pressed : i === active ? keyLook.selected : keyLook.idle;
      // light comes on fast and fades out slowly, like a warm backlight
      k.glow += (want - k.glow) * Math.min(1, dt * (want > k.glow ? 22 : 5));
      k.material.emissiveIntensity = k.glow * exposure;
      if (k.led) k.led.emissiveIntensity = (i === active ? 2.4 : 0) * exposure;
    });
  });

  // ── interaction ───────────────────────────────────────────────────────
  const lastClick = useRef(0);
  const click = () => {
    const now = performance.now();
    if (now - lastClick.current > 28) {
      lastClick.current = now;
      sounds.knobDetent();
    }
  };

  const turn = (index: number, to: number) => {
    const n = KNOBS[index].detents;
    const before = Math.round(knobValue(index) * n);
    setKnobValue(index, to);
    if (Math.round(knobValue(index) * n) !== before) click();
  };

  const onPointerDown = (e: ThreeEvent<PointerEvent>) => {
    const hit = controlOf(e.object);
    if (!hit) return;
    e.stopPropagation();
    sounds.init();
    ensureAudio();
    if (orbit) orbit.enabled = false;

    if (hit.control.kind === 'key') {
      const k = parts.keys[hit.control.index];
      if (!k) return;
      k.target = 1;
      sounds.buttonDown();
      radio.selectGenre(PRESET_GENRES[hit.control.index]);
      const up = () => {
        k.target = 0;
        sounds.buttonUp();
        if (orbit) orbit.enabled = true;
        window.removeEventListener('pointerup', up);
      };
      window.addEventListener('pointerup', up);
      return;
    }

    const index = hit.control.index;
    const start = { x: e.clientX, y: e.clientY, v: knobValue(index) };
    document.body.style.cursor = 'grabbing';
    const move = (ev: PointerEvent) => {
      // drag right or up = clockwise; 300 px for the full sweep (finer with Shift)
      const px = ev.clientX - start.x - (ev.clientY - start.y);
      const scale = ev.shiftKey ? 1200 : 300;
      turn(index, start.v + px / scale);
    };
    const up = () => {
      document.body.style.cursor = '';
      if (orbit) orbit.enabled = true;
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', up);
    };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
  };

  const onWheel = (e: ThreeEvent<WheelEvent>) => {
    const hit = controlOf(e.object);
    if (!hit || hit.control.kind !== 'knob') return;
    e.stopPropagation();
    ensureAudio();
    const i = hit.control.index;
    const step = KNOBS[i].key === 'tuner' ? 1 / 205 : 1 / 48;
    turn(i, knobValue(i) + (e.deltaY < 0 ? step : -step));
  };

  const onPointerOver = (e: ThreeEvent<PointerEvent>) => {
    const hit = controlOf(e.object);
    if (!hit) return;
    e.stopPropagation();
    document.body.style.cursor = hit.control.kind === 'knob' ? 'grab' : 'pointer';
    if (orbit) orbit.enableZoom = false; // the wheel turns the knob instead
  };
  const onPointerOut = (e: ThreeEvent<PointerEvent>) => {
    if (!controlOf(e.object)) return;
    document.body.style.cursor = '';
    if (orbit) orbit.enableZoom = true;
  };

  return (
    <primitive
      object={scene}
      onPointerDown={onPointerDown}
      onWheel={onWheel}
      onPointerOver={onPointerOver}
      onPointerOut={onPointerOut}
    />
  );
}
