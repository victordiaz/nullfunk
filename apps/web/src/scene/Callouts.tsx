import { useMemo, useRef, type ReactNode } from 'react';
import { useFrame } from '@react-three/fiber';
import { Text } from '@react-three/drei';
import * as THREE from 'three';
import { lineAt, NARRATION, tour } from '../film/tour';
import { sceneData } from './sceneData';

/**
 * Blueprint callouts drawn into the 3D scene, like the product reference: hairline
 * dimension lines on the floor, an orange leader from the knobs to the DjDirective
 * JSON typed flat on the floor, and the partners set flat in front of the device.
 * No boxes, no screen-space cards. Coordinates are in the device's frame
 * (metres; +x = knob end, +z = front, y = up; the body is 300 × 256 mm).
 */

const asset = (p: string) => `${import.meta.env.BASE_URL}${p}`;
const MONO = asset('fonts/IBMPlexMono-Regular.ttf');
const SANS = asset('fonts/IBMPlexSans-Light.ttf');
const WHITE = '#e9eef2';
const ORANGE = '#ff8a3d';
const FLOOR = 0.0012;
const FLAT: [number, number, number] = [-Math.PI / 2, 0, 0];
const W = 0.15; // half width
const D = 0.128; // half depth

type V = [number, number, number];

// ── which callouts show when ─────────────────────────────────────────────────
type Group = 'dims' | 'json' | 'partners';
const FILM_LINES: Record<Group, string[]> = {
  dims: ['01'], // size callouts only open the film, then go away
  json: [], // JSON overlays for Presets 01 & 02 render via CommercialOverlays
  partners: ['07'],
};
/** Opacity when exploring (outside the film) and how long it stays after entering (s). */
const EXPLORE: Record<Group, { alpha: number; secs: number }> = {
  dims: { alpha: 0.7, secs: 6 },
  json: { alpha: 0, secs: 0 },
  partners: { alpha: 0, secs: 0 },
};

interface Anim {
  alpha: number;
  /** 0..1 draw-on progress of the lines */
  draw: number;
  /** seconds since the group started showing */
  shown: number;
}

/** Film time at which the contiguous run of this group's lines containing `index` starts. */
function blockStart(group: Group, index: number): number {
  let i = index;
  while (i > 0 && FILM_LINES[group].includes(NARRATION[i - 1].id)) i--;
  let t = 0;
  for (let k = 0; k < i; k++) t += NARRATION[k].secs;
  return t;
}

function useGroupAnim(group: Group) {
  const anim = useRef<Anim>({ alpha: 0, draw: 0, shown: 0 });
  const explore = useRef(0); // seconds since entering explore mode
  useFrame((_, rawDt) => {
    const dt = Math.min(rawDt, 0.1);
    const a = anim.current;
    if (tour.active) {
      explore.current = 0;
      // in the film, everything follows the film clock (stays in sync when seeking)
      const { index, line } = lineAt(tour.now);
      const on = tour.started && FILM_LINES[group].includes(line.id);
      a.alpha += ((on ? 1 : 0) - a.alpha) * Math.min(1, dt * (on ? 2.4 : 3.5));
      if (on) {
        a.shown = tour.now - blockStart(group, index);
        a.draw = Math.min(1, a.shown / 1.6);
      } else if (a.alpha < 0.02) {
        a.shown = 0;
        a.draw = 0;
      }
      return;
    }
    explore.current += dt;
    const e = EXPLORE[group];
    const target = explore.current < e.secs ? e.alpha : 0;
    a.alpha += (target - a.alpha) * Math.min(1, dt * (target > a.alpha ? 2.4 : 1.2));
    if (target > 0) {
      a.shown += dt;
      a.draw = Math.min(1, a.draw + dt / 1.6);
    } else if (a.alpha < 0.02) {
      a.shown = 0;
      a.draw = 0;
    }
  });
  return anim;
}

// ── primitives ───────────────────────────────────────────────────────────────
/** A polyline that draws itself on (densified so the draw range moves smoothly). */
function DrawLine({ points, color = WHITE, opacity = 0.55, anim, delay = 0 }: { points: V[]; color?: string; opacity?: number; anim: React.RefObject<Anim>; delay?: number }) {
  const line = useMemo(() => {
    const pts: THREE.Vector3[] = [];
    for (let i = 0; i < points.length - 1; i++) {
      const a = new THREE.Vector3(...points[i]);
      const b = new THREE.Vector3(...points[i + 1]);
      const n = Math.max(2, Math.ceil(a.distanceTo(b) / 0.002));
      for (let k = 0; k < n; k++) pts.push(a.clone().lerp(b, k / n));
    }
    pts.push(new THREE.Vector3(...points[points.length - 1]));
    const geo = new THREE.BufferGeometry().setFromPoints(pts);
    const mat = new THREE.LineBasicMaterial({ color, transparent: true, opacity: 0, depthWrite: false, fog: false });
    const l = new THREE.Line(geo, mat);
    l.renderOrder = 3;
    return l;
  }, [points, color]);
  useFrame(() => {
    const a = anim.current;
    if (!a) return;
    const k = THREE.MathUtils.clamp((a.draw - delay) / (1 - delay), 0, 1);
    const count = line.geometry.attributes.position.count;
    line.geometry.setDrawRange(0, Math.max(0, Math.round(count * k)));
    (line.material as THREE.LineBasicMaterial).opacity = opacity * a.alpha;
    line.visible = a.alpha > 0.005 && k > 0;
  });
  return <primitive object={line} />;
}

/** Text that fades with its group; `appear` (seconds after the group shows) staggers it. */
function FadeText({ anim, appear = 0, opacity = 1, children, ...props }: { anim: React.RefObject<Anim>; appear?: number; opacity?: number; children: ReactNode } & Record<string, unknown>) {
  const ref = useRef<THREE.Mesh & { fillOpacity: number }>(null);
  useFrame(() => {
    const a = anim.current;
    const t = ref.current;
    if (!a || !t) return;
    const k = THREE.MathUtils.clamp((a.shown - appear) / 0.35, 0, 1);
    t.fillOpacity = opacity * a.alpha * k;
    t.visible = t.fillOpacity > 0.003;
  });
  return (
    <Text ref={ref} renderOrder={4} material-depthWrite={false} material-fog={false} {...props}>
      {children}
    </Text>
  );
}

/** Architectural dimension: line with 45° ticks, extension lines, label alongside. */
function Dimension({ a, b, ext, label, anim, color = WHITE, labelSide = 1 }: { a: V; b: V; ext?: [V, V][]; label: string; anim: React.RefObject<Anim>; color?: string; labelSide?: number }) {
  const { ticks, mid, angle, normal } = useMemo(() => {
    const A = new THREE.Vector3(...a);
    const B = new THREE.Vector3(...b);
    const dir = B.clone().sub(A).normalize();
    // 45° tick in the floor plane
    const t = new THREE.Vector3(dir.x - dir.z, 0, dir.z + dir.x).normalize().multiplyScalar(0.005);
    const tick = (p: THREE.Vector3): V[] => [p.clone().sub(t).toArray() as V, p.clone().add(t).toArray() as V];
    const nrm = new THREE.Vector3(-dir.z, 0, dir.x).multiplyScalar(labelSide);
    return {
      ticks: [tick(A), tick(B)],
      mid: A.clone().add(B).multiplyScalar(0.5),
      angle: Math.atan2(-dir.z, dir.x),
      normal: nrm,
    };
  }, [a, b, labelSide]);
  const pos = mid.clone().addScaledVector(normal, 0.009);
  return (
    <group>
      <DrawLine points={[a, b]} color={color} anim={anim} />
      {ticks.map((t, i) => (
        <DrawLine key={i} points={t} color={color} opacity={0.8} anim={anim} delay={0.5} />
      ))}
      {ext?.map((e, i) => (
        <DrawLine key={`e${i}`} points={e} color={color} opacity={0.25} anim={anim} />
      ))}
      <FadeText anim={anim} appear={1.1} opacity={0.8} font={MONO} fontSize={0.0075} color={color} anchorX="center" anchorY="middle" position={pos.toArray() as V} rotation={[-Math.PI / 2, 0, angle]}>
        {label}
      </FadeText>
    </group>
  );
}

// ── the three callout groups ─────────────────────────────────────────────────
function Dimensions() {
  const anim = useGroupAnim('dims');
  const y = FLOOR;
  return (
    <group>
      {/* width, behind the device */}
      <Dimension
        anim={anim}
        a={[-W, y, -D - 0.045]}
        b={[W, y, -D - 0.045]}
        ext={[
          [[-W, y, -D - 0.006], [-W, y, -D - 0.055]],
          [[W, y, -D - 0.006], [W, y, -D - 0.055]],
        ]}
        label="300"
        labelSide={-1}
      />
      {/* depth, along the left side */}
      <Dimension
        anim={anim}
        a={[-W - 0.045, y, D]}
        b={[-W - 0.045, y, -D]}
        ext={[
          [[-W - 0.006, y, D], [-W - 0.055, y, D]],
          [[-W - 0.006, y, -D], [-W - 0.055, y, -D]],
        ]}
        label="256"
      />
      {/* height of the tall back edge, standing at the back-right corner */}
      <DrawLine anim={anim} points={[[W + 0.03, 0, -D], [W + 0.03, 0.061, -D]]} />
      <DrawLine anim={anim} opacity={0.8} delay={0.5} points={[[W + 0.025, 0.061, -D], [W + 0.035, 0.061, -D]]} />
      <DrawLine anim={anim} opacity={0.8} delay={0.5} points={[[W + 0.025, 0, -D], [W + 0.035, 0, -D]]} />
      <FadeText anim={anim} appear={1.1} opacity={0.8} font={MONO} fontSize={0.0075} color={WHITE} anchorX="left" anchorY="middle" position={[W + 0.038, 0.03, -D]}>
        61
      </FadeText>
      <FadeText anim={anim} appear={1.4} opacity={0.45} font={MONO} fontSize={0.0055} color={WHITE} anchorX="left" anchorY="middle" position={[-W - 0.03, y, D + 0.045]} rotation={FLAT} letterSpacing={0.08}>
        NULLFUNK NF-01 / REV.B · 1:1
      </FadeText>
    </group>
  );
}

const JSON_LINES: { text: string; hi?: boolean }[] = [
  { text: '{' },
  { text: '  "station_name": "BRINE & MOSS RELAY",' },
  { text: '  "genre": "downtempo",', hi: true },
  { text: '  "bpm": 86,', hi: true },
  { text: '  "key": "G minor",', hi: true },
  { text: '  "energy": 0.44,' },
  { text: '  "mutation_rate": 0.32,' },
  { text: '  "filter_mode": "low_pass",' },
  { text: '  "filter_cutoff": 2400.0,', hi: true },
  { text: '  "filter_resonance": 0.28,' },
  { text: '  "radio_static": 0.14,' },
  { text: '  "tape_wear": 0.26,' },
  { text: '  "delay_mix": 0.42,' },
  { text: '  "reverb_mix": 0.48,' },
  { text: '  "transition_bars": 4,' },
  { text: '  "muted_roles": ["arp"]' },
  { text: '}' },
];

function JsonDirective() {
  const anim = useGroupAnim('json');
  // flat on the floor in front of the device's right corner (clear of the presenters)
  const x0 = 0.05;
  const z0 = D + 0.07;
  const step = 0.0158;
  return (
    <group>
      {/* leaders: from the TUNE (chrome) and VOLUME (black) knobs out to the floor text */}
      {/* TUNE → down the right wall → across, just above the prompt line, ending at its left */}
      <DrawLine anim={anim} color={ORANGE} opacity={0.9} points={[[0.138, 0.062, 0.036], [0.172, 0.062, 0.036], [0.172, FLOOR, 0.036], [0.172, FLOOR, z0 - 0.04], [x0 - 0.012, FLOOR, z0 - 0.04], [x0 - 0.012, FLOOR, z0 - 0.024]]} />
      {/* VOLUME → out past the text block → forward → into the filter_cutoff row */}
      <DrawLine anim={anim} color={ORANGE} opacity={0.6} delay={0.15} points={[[0.134, 0.07, -0.023], [0.29, 0.07, -0.023], [0.29, FLOOR, -0.023], [0.29, FLOOR, z0 + step * 8], [x0 + 0.205, FLOOR, z0 + step * 8]]} />
      <FadeText anim={anim} appear={0.6} font={MONO} fontSize={0.0085} color={ORANGE} anchorX="left" anchorY="middle" position={[x0, FLOOR, z0 - 0.022]} rotation={FLAT} letterSpacing={0.02}>
        {'PROMPT  "salty green"  →  DjDirective'}
      </FadeText>
      {JSON_LINES.map((l, i) => (
        <FadeText
          key={i}
          anim={anim}
          appear={1.0 + i * 0.38}
          opacity={l.hi ? 1 : 0.82}
          font={MONO}
          fontSize={0.0082}
          color={l.hi ? ORANGE : WHITE}
          anchorX="left"
          anchorY="middle"
          position={[x0, FLOOR, z0 + i * step]}
          rotation={FLAT}
        >
          {l.text}
        </FadeText>
      ))}
      <FadeText anim={anim} appear={8} opacity={0.5} font={MONO} fontSize={0.0058} color={WHITE} anchorX="left" anchorY="middle" position={[x0, FLOOR, z0 + JSON_LINES.length * step + 0.008]} rotation={FLAT} letterSpacing={0.06}>
        16-FIELD DJDIRECTIVE · RUST-CLAMPED · 0 MS CLOUD
      </FadeText>
    </group>
  );
}

function Partners() {
  const anim = useGroupAnim('partners');
  const zLine = D + 0.05;
  return (
    <group>
      <Dimension
        anim={anim}
        color={ORANGE}
        a={[-W, FLOOR, zLine]}
        b={[W, FLOOR, zLine]}
        ext={[
          [[-W, FLOOR, D + 0.006], [-W, FLOOR, zLine + 0.01]],
          [[W, FLOOR, D + 0.006], [W, FLOOR, zLine + 0.01]],
        ]}
        label="300"
        labelSide={-1}
      />
      <FadeText anim={anim} appear={0.9} font={SANS} fontSize={0.021} color={WHITE} anchorX="center" anchorY="middle" position={[0, FLOOR, zLine + 0.034]} rotation={FLAT} letterSpacing={0.02}>
        DISTIL LABS · GEMINI · TAVILY · F13 · AIKIDO
      </FadeText>
      <FadeText anim={anim} appear={1.6} opacity={0.5} font={MONO} fontSize={0.0062} color={WHITE} anchorX="center" anchorY="middle" position={[0, FLOOR, zLine + 0.062]} rotation={FLAT} letterSpacing={0.1}>
        BUILT WITH THE BIG BERLIN HACK PARTNERS
      </FadeText>
    </group>
  );
}

export function Callouts() {
  const { position, yawDeg } = sceneData.radio;
  return (
    <group position={position} rotation={[0, THREE.MathUtils.degToRad(yawDeg), 0]}>
      <Dimensions />
      <JsonDirective />
      <Partners />
    </group>
  );
}
