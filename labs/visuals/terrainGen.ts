import type { HudPalette } from './types';

export interface PoiPoint {
  id: string;
  label: string;
  /** Normalized grid coordinates in [-0.5, 0.5] */
  nx: number;
  nz: number;
  /** Base normalized height [0, 1] */
  baseHeight: number;
  icon: 'peak' | 'circle' | 'diamond' | 'star' | 'triangle' | 'hex' | 'target';
  /** Outward radial direction for ORTHO 2 callouts */
  outAngle: number;
}

export interface ContourSegment {
  x1: number;
  z1: number;
  x2: number;
  z2: number;
  level: number;
}

export interface TerrainData {
  gridSize: number;
  /** Normalized heights in [0, 1], length = gridSize * gridSize */
  heights: Float32Array;
  /** 8x8 cell average elevation [0, 1] for DAT scan grid */
  cellMeans: Float32Array;
  /** 8x8 cell max elevation [0, 1] */
  cellMaxes: Float32Array;
  pois: PoiPoint[];
}

// Fast deterministic 2D hash & value noise
function hash2(ix: number, iz: number, seed: number): number {
  let n = Math.imul(ix, 374761393) + Math.imul(iz, 668265263) + Math.imul(seed, 1442695041);
  n = (n ^ (n >>> 13)) >>> 0;
  n = Math.imul(n, 1274126177) >>> 0;
  return ((n ^ (n >>> 16)) >>> 0) / 4294967295;
}

function smoothstep(t: number): number {
  return t * t * (3 - 2 * t);
}

function lerp(a: number, b: number, t: number): number {
  return a + (b - a) * t;
}

function valueNoise2D(x: number, z: number, seed: number): number {
  const ix = Math.floor(x);
  const iz = Math.floor(z);
  const fx = smoothstep(x - ix);
  const fz = smoothstep(z - iz);

  const a = hash2(ix, iz, seed);
  const b = hash2(ix + 1, iz, seed);
  const c = hash2(ix, iz + 1, seed);
  const d = hash2(ix + 1, iz + 1, seed);

  const ab = a + (b - a) * fx;
  const cd = c + (d - c) * fx;
  return ab + (cd - ab) * fz;
}

function fbm(x: number, z: number, seed: number, octaves: number): number {
  let sum = 0;
  let amp = 0.5;
  let freq = 1;
  let norm = 0;
  for (let i = 0; i < octaves; i++) {
    sum += amp * valueNoise2D(x * freq, z * freq, seed + i * 31);
    norm += amp;
    freq *= 2.04;
    amp *= 0.5;
  }
  return sum / norm;
}

function ridgedFbm(x: number, z: number, seed: number, octaves: number): number {
  let sum = 0;
  let amp = 0.55;
  let freq = 1;
  let weight = 1;
  let norm = 0;
  for (let i = 0; i < octaves; i++) {
    const n = valueNoise2D(x * freq, z * freq, seed + i * 53);
    let signal = 1 - Math.abs(n * 2 - 1);
    signal = signal * signal * weight;
    weight = Math.min(1, Math.max(0.25, signal * 1.8));
    sum += signal * amp;
    norm += amp;
    freq *= 2.12;
    amp *= 0.48;
  }
  return sum / norm;
}

function gaussian(dx: number, dz: number, sigma: number): number {
  return Math.exp(-(dx * dx + dz * dz) / (2 * sigma * sigma));
}

export function generateTerrainData(
  preset: HudPalette,
  gridSize = 96
): TerrainData {
  const heights = new Float32Array(gridSize * gridSize);
  const seed = preset.seed;
  const arch = preset.archetype;

  let minH = Infinity;
  let maxH = -Infinity;

  for (let j = 0; j < gridSize; j++) {
    const v = j / (gridSize - 1) - 0.5; // [-0.5, 0.5]
    for (let i = 0; i < gridSize; i++) {
      const u = i / (gridSize - 1) - 0.5; // [-0.5, 0.5]

      // Domain warping for natural alpine ridges
      const warpX = (fbm(u * 3.2 + 4.1, v * 3.2 - 1.7, seed + 7, 3) - 0.5) * 0.22;
      const warpZ = (fbm(u * 3.2 - 2.3, v * 3.2 + 5.4, seed + 19, 3) - 0.5) * 0.22;
      const wu = u + warpX;
      const wv = v + warpZ;

      const ridges = ridgedFbm(wu * 4.0, wv * 4.0, seed + 101, 5);
      const base = fbm(wu * 2.4, wv * 2.4, seed + 203, 4);
      const micro = ridgedFbm(u * 10.5, v * 10.5, seed + 307, 3);

      let macro = 0;
      if (arch === 'caldera') {
        // Central alpine peaks flanked by glacial lake basins (very close to the video!)
        const peak1 = 0.88 * gaussian(u - 0.05, v + 0.06, 0.19);
        const peak2 = 0.58 * gaussian(u + 0.22, v - 0.16, 0.18);
        const peak3 = 0.44 * gaussian(u - 0.25, v - 0.18, 0.17);
        const basin1 = 0.55 * gaussian(u + 0.18, v + 0.18, 0.14);
        const basin2 = 0.42 * gaussian(u - 0.24, v + 0.14, 0.13);
        const basin3 = 0.36 * gaussian(u + 0.02, v - 0.24, 0.13);
        macro = 0.28 + peak1 + peak2 + peak3 - basin1 - basin2 - basin3;
      } else if (arch === 'massif') {
        // Sweeping diagonal alpine massif with twin cirque lakes
        const ridgeLine = Math.exp(-Math.pow((u * 0.75 + v * 0.66), 2) / 0.045);
        const peakMain = 0.72 * gaussian(u + 0.08, v - 0.08, 0.2);
        const lake1 = 0.52 * gaussian(u - 0.2, v - 0.18, 0.15);
        const lake2 = 0.46 * gaussian(u + 0.22, v + 0.2, 0.14);
        macro = 0.26 + 0.48 * ridgeLine + peakMain - lake1 - lake2;
      } else if (arch === 'cirque') {
        // Amphitheater ring around a deep central turquoise lake
        const r = Math.hypot(u * 1.05, v * 1.05);
        const ring = 0.74 * Math.exp(-Math.pow(r - 0.27, 2) / 0.018);
        const centralLake = 0.62 * gaussian(u + 0.02, v - 0.01, 0.15);
        const northSpire = 0.48 * gaussian(u - 0.06, v + 0.26, 0.15);
        macro = 0.28 + ring + northSpire - centralLake;
      } else {
        // Volcanic twin-peak ridge with deep caldera lakes
        const peakA = 0.85 * gaussian(u + 0.14, v + 0.12, 0.17);
        const peakB = 0.74 * gaussian(u - 0.18, v - 0.12, 0.17);
        const craterLake = 0.6 * gaussian(u - 0.02, v + 0.02, 0.14);
        const sideLake = 0.35 * gaussian(u + 0.26, v - 0.22, 0.12);
        macro = 0.25 + peakA + peakB - craterLake - sideLake;
      }

      // Combine macro landform + ridged mountain detail + micro crags
      let h = macro * 0.62 + ridges * 0.34 + base * 0.12 + micro * 0.08;

      // Keep outer rim gently elevated above lake basins so lakes sit enclosed inside the diorama
      const edgeDist = Math.max(Math.abs(u), Math.abs(v));
      if (edgeDist > 0.36) {
        const rimT = smoothstep((edgeDist - 0.36) / 0.14);
        h = Math.max(h, lerp(h, 0.46 + base * 0.16, rimT * 0.65));
      }

      heights[j * gridSize + i] = h;
      if (h < minH) minH = h;
      if (h > maxH) maxH = h;
    }
  }

  // Normalize heights strictly to [0, 1]
  const span = Math.max(0.0001, maxH - minH);
  let peakI = 0;
  let peakJ = 0;
  let peakVal = -1;

  for (let j = 0; j < gridSize; j++) {
    for (let i = 0; i < gridSize; i++) {
      const idx = j * gridSize + i;
      const nh = (heights[idx] - minH) / span;
      // Slight power curve for crisp mountain peaks and wider flat valleys
      const shaped = Math.pow(nh, 1.18);
      heights[idx] = shaped;

      if (i > 6 && i < gridSize - 7 && j > 6 && j < gridSize - 7 && shaped > peakVal) {
        peakVal = shaped;
        peakI = i;
        peakJ = j;
      }
    }
  }

  // Compute 8x8 cell elevation stats for the DAT scan grid
  const cellMeans = new Float32Array(64);
  const cellMaxes = new Float32Array(64);
  const cellSpan = gridSize / 8;
  for (let cy = 0; cy < 8; cy++) {
    for (let cx = 0; cx < 8; cx++) {
      let sum = 0;
      let count = 0;
      let mx = 0;
      const i0 = Math.floor(cx * cellSpan);
      const i1 = Math.min(gridSize - 1, Math.floor((cx + 1) * cellSpan));
      const j0 = Math.floor(cy * cellSpan);
      const j1 = Math.min(gridSize - 1, Math.floor((cy + 1) * cellSpan));
      for (let j = j0; j <= j1; j++) {
        for (let i = i0; i <= i1; i++) {
          const val = heights[j * gridSize + i];
          sum += val;
          if (val > mx) mx = val;
          count++;
        }
      }
      const cIdx = cy * 8 + cx;
      cellMeans[cIdx] = count > 0 ? sum / count : 0;
      cellMaxes[cIdx] = mx;
    }
  }

  // Generate 7 tactical POIs: PEAK + A..F distributed around the terrain
  const sampleH = (nx: number, nz: number) => {
    const fi = Math.max(0, Math.min(gridSize - 1, Math.round((nx + 0.5) * (gridSize - 1))));
    const fj = Math.max(0, Math.min(gridSize - 1, Math.round((nz + 0.5) * (gridSize - 1))));
    return heights[fj * gridSize + fi];
  };

  const peakNx = peakI / (gridSize - 1) - 0.5;
  const peakNz = peakJ / (gridSize - 1) - 0.5;

  const poiCandidates: Array<{
    id: string;
    label: string;
    icon: PoiPoint['icon'];
    angle: number;
    radius: number;
  }> = [
    { id: 'A', label: 'A', icon: 'target', angle: 0.25, radius: 0.24 },
    { id: 'B', label: 'B', icon: 'diamond', angle: -0.95, radius: 0.26 },
    { id: 'C', label: 'C', icon: 'star', angle: 1.05, radius: 0.22 },
    { id: 'D', label: 'D', icon: 'triangle', angle: 2.15, radius: 0.25 },
    { id: 'E', label: 'E', icon: 'hex', angle: 3.1, radius: 0.23 },
    { id: 'F', label: 'F', icon: 'circle', angle: -2.15, radius: 0.25 },
  ];

  const pois: PoiPoint[] = [
    {
      id: 'PEAK',
      label: 'PEAK',
      nx: peakNx,
      nz: peakNz,
      baseHeight: peakVal,
      icon: 'peak',
      outAngle: -Math.PI / 2,
    },
  ];

  for (let k = 0; k < poiCandidates.length; k++) {
    const c = poiCandidates[k];
    const jitterAngle = (hash2(k, seed, 91) - 0.5) * 0.45;
    const jitterRad = (hash2(k, seed, 149) - 0.5) * 0.09;
    const ang = c.angle + jitterAngle;
    const rad = c.radius + jitterRad;
    const nx = Math.max(-0.38, Math.min(0.38, Math.cos(ang) * rad));
    const nz = Math.max(-0.38, Math.min(0.38, Math.sin(ang) * rad));
    pois.push({
      id: c.id,
      label: c.label,
      nx,
      nz,
      baseHeight: sampleH(nx, nz),
      icon: c.icon,
      outAngle: ang,
    });
  }

  return {
    gridSize,
    heights,
    cellMeans,
    cellMaxes,
    pois,
  };
}

/**
 * Marching Squares contour line extraction on the normalized heightfield.
 * Returns line segments in normalized [-0.5, 0.5] x [-0.5, 0.5] coordinates.
 */
export function extractContours(
  data: TerrainData,
  levels: number[],
  step = 2
): ContourSegment[] {
  const { gridSize, heights } = data;
  const segments: ContourSegment[] = [];
  const invN = 1 / (gridSize - 1);

  for (const level of levels) {
    for (let j = 0; j < gridSize - step; j += step) {
      for (let i = 0; i < gridSize - step; i += step) {
        const h00 = heights[j * gridSize + i];
        const h10 = heights[j * gridSize + (i + step)];
        const h11 = heights[(j + step) * gridSize + (i + step)];
        const h01 = heights[(j + step) * gridSize + i];

        let mask = 0;
        if (h00 >= level) mask |= 1;
        if (h10 >= level) mask |= 2;
        if (h11 >= level) mask |= 4;
        if (h01 >= level) mask |= 8;

        if (mask === 0 || mask === 15) continue;

        const x0 = i * invN - 0.5;
        const x1 = (i + step) * invN - 0.5;
        const z0 = j * invN - 0.5;
        const z1 = (j + step) * invN - 0.5;

        const interp = (a: number, b: number, va: number, vb: number) => {
          const d = vb - va;
          if (Math.abs(d) < 1e-6) return (a + b) * 0.5;
          return a + ((level - va) / d) * (b - a);
        };

        const pts: Array<[number, number]> = [];
        // Top edge (00-10)
        if ((mask & 1) !== ((mask >> 1) & 1)) {
          pts.push([interp(x0, x1, h00, h10), z0]);
        }
        // Right edge (10-11)
        if (((mask >> 1) & 1) !== ((mask >> 2) & 1)) {
          pts.push([x1, interp(z0, z1, h10, h11)]);
        }
        // Bottom edge (11-01)
        if (((mask >> 2) & 1) !== ((mask >> 3) & 1)) {
          pts.push([interp(x1, x0, h11, h01), z1]);
        }
        // Left edge (01-00)
        if (((mask >> 3) & 1) !== (mask & 1)) {
          pts.push([x0, interp(z1, z0, h01, h00)]);
        }

        if (pts.length >= 2) {
          segments.push({
            x1: pts[0][0],
            z1: pts[0][1],
            x2: pts[1][0],
            z2: pts[1][1],
            level,
          });
        }
        if (pts.length === 4) {
          segments.push({
            x1: pts[2][0],
            z1: pts[2][1],
            x2: pts[3][0],
            z2: pts[3][1],
            level,
          });
        }
      }
    }
  }

  return segments;
}
