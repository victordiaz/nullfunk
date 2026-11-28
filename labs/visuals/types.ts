export type OrthoMode = 'persp' | 'ortho1' | 'ortho2';

export interface HudPalette {
  id: string;
  name: string;
  /** Primary wireframe & contour color */
  primary: string;
  /** Secondary / highlight fill color (e.g. hatched scan cells) */
  scanFill: string;
  /** Callout border & text accent */
  callout: string;
  /** Surface POI badge accent */
  poiAccent: string;
  /** Water surface shallow/deep colors */
  waterShallow: string;
  waterDeep: string;
  /** Terrain seed */
  seed: number;
  /** Terrain archetype */
  archetype: 'caldera' | 'massif' | 'cirque' | 'crater';
}

export interface TopoState {
  // Top row rotary knobs (0..1)
  sun: number;
  layer: number;
  tilt: number;
  spin: number;

  // Middle row vertical faders (0..1)
  geoRes: number;
  scan: number;
  altitude: number;
  h2o: number;

  // Bottom row mechanical switches
  bootup: boolean;
  orthoMode: OrthoMode;
  presetIndex: number;
}

export const HUD_PRESETS: HudPalette[] = [
  {
    id: 'thermal-amber',
    name: 'THERMAL AMBER',
    primary: '#ff6a1a',
    scanFill: '#ff9d2e',
    callout: '#ff8a3d',
    poiAccent: '#ff551a',
    waterShallow: '#14d4c8',
    waterDeep: '#097387',
    seed: 42,
    archetype: 'caldera',
  },
  {
    id: 'tactical-emerald',
    name: 'TACTICAL EMERALD',
    primary: '#ff5e26',
    scanFill: '#22e56b',
    callout: '#34f57b',
    poiAccent: '#ff5a26',
    waterShallow: '#18decb',
    waterDeep: '#0b7d85',
    seed: 137,
    archetype: 'massif',
  },
  {
    id: 'arctic-sonar',
    name: 'ARCTIC SONAR',
    primary: '#2be3ff',
    scanFill: '#e056fd',
    callout: '#5ef0ff',
    poiAccent: '#2be3ff',
    waterShallow: '#1ec8e8',
    waterDeep: '#0a5e8c',
    seed: 271,
    archetype: 'cirque',
  },
  {
    id: 'crimson-recon',
    name: 'CRIMSON RECON',
    primary: '#ff3b30',
    scanFill: '#ffbe2e',
    callout: '#ff6b4a',
    poiAccent: '#ff3b30',
    waterShallow: '#1ad1b8',
    waterDeep: '#0c6878',
    seed: 509,
    archetype: 'crater',
  },
];

export const ORTHO2_PALETTE: Pick<
  HudPalette,
  'primary' | 'scanFill' | 'callout' | 'poiAccent'
> = {
  primary: '#35e4ff',
  scanFill: '#d96bff',
  callout: '#5ef0ff',
  poiAccent: '#35e4ff',
};

export const INITIAL_TOPO_STATE: TopoState = {
  sun: 0.32,
  layer: 0.68,
  tilt: 0.42,
  spin: 0.14,

  geoRes: 0.62,
  scan: 0.52,
  altitude: 0.62,
  h2o: 0.44,

  bootup: true,
  orthoMode: 'persp',
  presetIndex: 0,
};
