import { useEffect, useLayoutEffect, useMemo, useRef } from 'react';
import { useFrame, useThree, type ThreeEvent } from '@react-three/fiber';
import { useGLTF } from '@react-three/drei';
import { useControls } from 'leva';
import * as THREE from 'three';
import {
  drawScreen,
  LAYOUT_NAMES,
  LIVE_GENRES,
  loadScreenFont,
  PALETTE_NAMES,
  PALETTES,
  radio,
  SCREEN_H,
  SCREEN_W,
  seekStation,
  setTransportState,
  type LayoutName,
  type LiveGenre,
  type PaletteName,
  type RadioControls,
} from '@nullfunk/screen';
import { sounds } from '../radio/sounds';
import { wasmAudio } from '../audio/wasmAudioEngine';

interface RadioProps {
  url: string;
  /** Linear exposure multiplier (Blender's view exposure). */
  exposure: number;
  /** Controlled display layout from the top-level UI switcher. */
  layout?: LayoutName;
  /** Controlled instrument palette from the top-level UI switcher. */
  palette?: PaletteName;
  onLayoutChange?: (layout: LayoutName) => void;
  onPaletteChange?: (palette: PaletteName) => void;
}

/** Knob index (Blender object Knob0..5) → control, and its number of detents. */
const KNOBS: { key: keyof RadioControls; detents: number }[] = [
  { key: 'tuner', detents: 205 }, // 0.1 MHz per detent
  { key: 'band', detents: 2 }, //   3 positions
  { key: 'sweep', detents: 24 },
  { key: 'volume', detents: 24 },
  { key: 'gain', detents: 24 },
  { key: 'balance', detents: 24 },
];
const SWEEP = THREE.MathUtils.degToRad(270); // matches the printed tick ring (−135°…+135°)
const BUTTON_TRAVEL = 0.0012; // metres
const UP = new THREE.Vector3(0, 1, 0);

type ButtonAction = 'seek+' | 'seek-' | 'rec' | 'play' | 'stop';
type Control = { kind: 'knob'; index: number } | { kind: 'button'; action: ButtonAction };

/** Pushable parts (Blender object names) and what they do. */
const BUTTONS: Record<string, ButtonAction> = {
  Btn_Plus: 'seek+',
  Btn_Minus: 'seek-',
  Key_Rec: 'rec',
  Key_Play: 'play',
  Key_Stop: 'stop',
};

function controlOf(obj: THREE.Object3D | null): { node: THREE.Object3D; control: Control } | null {
  for (let o = obj; o; o = o.parent) {
    const k = /^Knob(\d)$/.exec(o.name);
    if (k) return { node: o, control: { kind: 'knob', index: Number(k[1]) } };
    if (o.name in BUTTONS) return { node: o, control: { kind: 'button', action: BUTTONS[o.name] } };
  }
  return null;
}

const knobValue = (i: number) => {
  const { key } = KNOBS[i];
  const v = radio.controls[key] as number;
  return key === 'band' ? v / 2 : v;
};

function setKnobValue(i: number, v: number) {
  const { key } = KNOBS[i];
  const c = Math.min(1, Math.max(0, v));
  if (key === 'band') radio.setControl('band', Math.round(c * 2) as 0 | 1 | 2);
  else radio.setControl(key, c);
}

/**
 * The exported scene plus everything live on the radio:
 * - surfaces with baked Cycles lighting (black base color + baked light as
 *   emissive; roughness/normal maps keep reflections live),
 * - the 2048×448 OLED screen rendered via `@nullfunk/screen` with 5 visual modes,
 *   6 NF-01 palettes, live model activity, and 28 genres,
 * - a real-time glass cover over the screen,
 * - turnable knobs, pushable +/− seek buttons and Rec/Play/Stop keys wired live to `NullfunkWasm`.
 */
export function Radio({
  url,
  exposure,
  layout = 'Wireframe',
  palette = 'NF-01 Amber',
  onLayoutChange,
  onPaletteChange,
}: RadioProps) {
  const { scene } = useGLTF(url);

  const [radioCtrl] = useControls('Radio', () => ({
    genre: {
      value: radio.snapshot.current_genre as string,
      options: LIVE_GENRES.map((g) => g.slug),
      onChange: (g: string) => {
        if (g !== radio.snapshot.current_genre) {
          radio.selectGenre(g as LiveGenre);
        }
      },
    },
    mockGenerator: { value: false, label: 'mock fallback' },
  }));

  const [display, setDisplay] = useControls('Display', () => ({
    layout: {
      value: layout as string,
      options: [...LAYOUT_NAMES],
      onChange: (next: string) => {
        onLayoutChange?.(next as LayoutName);
      },
    },
    palette: {
      value: palette as string,
      options: [...PALETTE_NAMES],
      onChange: (next: string) => {
        onPaletteChange?.(next as PaletteName);
      },
    },
    brightness: { value: 1, min: 0.2, max: 2.5, step: 0.05 },
  }));

  useEffect(() => {
    setDisplay({ layout, palette });
  }, [layout, palette, setDisplay]);

  useEffect(() => {
    if (!radio.live) {
      radio.mock = radioCtrl.mockGenerator;
    }
  }, [radioCtrl.mockGenerator]);

  const orbit = useThree((s) => s.controls) as unknown as { enabled: boolean; enableZoom: boolean } | null;

  // ── screen canvas ──────────────────────────────────────────────────────
  const screen = useMemo(() => {
    const canvas = document.createElement('canvas');
    canvas.width = SCREEN_W;
    canvas.height = SCREEN_H;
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
    const buttons = new Map<THREE.Object3D, { base: THREE.Vector3; press: number; target: number }>();
    scene.traverse((o) => {
      const k = /^Knob(\d)$/.exec(o.name);
      if (k) knobs[Number(k[1])] = { node: o, base: o.quaternion.clone() };
      if (o.name in BUTTONS) buttons.set(o, { base: o.position.clone(), press: 0, target: 0 });
    });
    return { knobs, buttons };
  }, [scene]);

  // ── materials ─────────────────────────────────────────────────────────
  useLayoutEffect(() => {
    scene.traverse((obj) => {
      const mesh = obj as THREE.Mesh;
      if (!mesh.isMesh) return;
      if (mesh.name === 'Radio_LiveScreen') {
        mesh.material = new THREE.MeshStandardMaterial({
          color: 0x000000,
          roughness: 0.35,
          emissive: 0xffffff,
          emissiveMap: screen.texture,
          // same brightness as the LCD green in the Blender scene (strength 3.8)
          emissiveIntensity: 3.8 * exposure,
          name: 'LiveScreenMaterial',
        });
        return;
      }
      if (mesh.name === 'Radio_DisplayGlass') {
        mesh.material = new THREE.MeshPhysicalMaterial({
          color: '#eef6f1',
          metalness: 0,
          roughness: 0.04,
          transmission: 1,
          thickness: 0.0012,
          ior: 1.5,
        });
        mesh.renderOrder = 2;
        return;
      }
      const mats = Array.isArray(mesh.material) ? mesh.material : [mesh.material];
      for (const mat of mats) {
        const m = mat as THREE.MeshStandardMaterial;
        if (m.userData.exposureApplied) continue;
        m.userData.exposureApplied = true;
        // exposure is a linear scale on all light reaching the camera
        if ('emissiveIntensity' in m) m.emissiveIntensity *= exposure;
        if (m.emissiveMap) m.emissiveMap.anisotropy = 8;
      }
    });
  }, [scene, exposure, screen]);

  useEffect(() => {
    loadScreenFont(`${import.meta.env.BASE_URL}fonts/Orbitron.ttf`).catch(() => undefined);
  }, []);

  useEffect(() => {
    scene.traverse((o) => {
      const m = (o as THREE.Mesh).material as THREE.MeshStandardMaterial | undefined;
      if (m?.name === 'LiveScreenMaterial') m.emissiveIntensity = 3.8 * exposure * display.brightness;
    });
  }, [scene, exposure, display.brightness]);

  const recLed = useMemo(() => {
    let m: THREE.MeshStandardMaterial | null = null;
    scene.traverse((o) => {
      const mat = (o as THREE.Mesh).material as THREE.MeshStandardMaterial | undefined;
      if (mat?.name === 'KX_KeyRed') m = mat;
    });
    return m as THREE.MeshStandardMaterial | null;
  }, [scene]);

  // ── per frame: screen, knob angles, button travel ─────────────────────
  const time = useRef(0);
  useFrame((_, dt) => {
    time.current += dt;
    radio.tick(dt);
    setTransportState(radio.transport);
    const activeLayout = layout ?? 'Wireframe';
    const activePalette = PALETTES[palette] ?? PALETTES['NF-01 Amber'];
    drawScreen(
      screen.ctx,
      radio.snapshot,
      radio.controls,
      time.current,
      activeLayout,
      activePalette,
      radio.world,
      radio.modelActivity,
    );
    screen.texture.needsUpdate = true;

    parts.knobs.forEach((k, i) => {
      if (!k) return;
      const angle = (knobValue(i) - 0.5) * SWEEP; // 0.5 → indicator at 12 o'clock
      k.node.quaternion.copy(k.base).multiply(new THREE.Quaternion().setFromAxisAngle(UP, -angle));
    });
    if (recLed) {
      const on = radio.transport.recording && Math.sin(time.current * 6) > -0.3;
      recLed.emissive.setRGB(1, 0.08, 0.05);
      recLed.emissiveIntensity = on ? 0.9 * exposure : 0; // low enough to stay saturated red under AgX
    }
    parts.buttons.forEach((b, node) => {
      b.press += (b.target - b.press) * Math.min(1, dt * 30);
      const up = UP.clone().applyQuaternion(node.quaternion);
      node.position.copy(b.base).addScaledVector(up, -BUTTON_TRAVEL * b.press);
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

  const ensureAudioUnlocked = () => {
    const { phase } = wasmAudio.getState();
    if (phase === 'idle' || phase === 'ready') {
      void wasmAudio.unlockAndPlay();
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
    if (orbit) orbit.enabled = false;

    if (hit.control.kind === 'button') {
      const b = parts.buttons.get(hit.node)!;
      b.target = 1;
      sounds.buttonDown();
      const action = hit.control.action;
      if (action === 'seek+' || action === 'seek-') {
        ensureAudioUnlocked();
        radio.tune(seekStation(radio.snapshot.frequency_mhz, action === 'seek+' ? 1 : -1).frequency_mhz);
      } else {
        radio.transportAction(action);
      }
      const up = () => {
        b.target = 0;
        sounds.buttonUp();
        if (orbit) orbit.enabled = true;
        window.removeEventListener('pointerup', up);
      };
      window.addEventListener('pointerup', up);
      return;
    }

    ensureAudioUnlocked();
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
    ensureAudioUnlocked();
    const i = hit.control.index;
    const step = KNOBS[i].key === 'band' ? 0.5 : KNOBS[i].key === 'tuner' ? 1 / 205 : 1 / 48;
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
