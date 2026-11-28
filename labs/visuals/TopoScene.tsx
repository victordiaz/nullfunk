import React, { useEffect, useRef } from 'react';
import * as THREE from 'three';
import {
  HUD_PRESETS,
  ORTHO2_PALETTE,
  type HudPalette,
  type TopoState,
} from './types';
import {
  extractContours,
  generateTerrainData,
  type ContourSegment,
  type PoiPoint,
  type TerrainData,
} from './terrainGen';

interface TopoSceneProps {
  state: TopoState;
  zoom: number;
  onDragOrbit?: (deltaSpin: number, deltaTilt: number) => void;
  onZoomChange?: (nextZoom: number) => void;
}

const BLOCK_SIZE = 4.2;
const HALF_BLOCK = BLOCK_SIZE / 2;
const SKIRT_DEPTH = 0.42;
const GRID_SIZE = 96;

function lerp(a: number, b: number, t: number): number {
  return a + (b - a) * t;
}

function clamp(v: number, lo: number, hi: number): number {
  return Math.max(lo, Math.min(hi, v));
}

function getEffectiveColors(state: TopoState, preset: HudPalette) {
  if (state.orthoMode === 'ortho2') {
    return {
      primary: ORTHO2_PALETTE.primary,
      scanFill: ORTHO2_PALETTE.scanFill,
      callout: ORTHO2_PALETTE.callout,
      poiAccent: ORTHO2_PALETTE.poiAccent,
    };
  }
  return {
    primary: preset.primary,
    scanFill: preset.scanFill,
    callout: preset.callout,
    poiAccent: preset.poiAccent,
  };
}

/** Sample quantized/smoothed height according to geoRes (0..1) */
function sampleTerrainHeight(
  data: TerrainData,
  i: number,
  j: number,
  geoRes: number
): number {
  const n = data.gridSize;
  // At low geoRes, quantize grid sampling into larger steps (blocky/low-poly feel)
  const step = Math.max(1, Math.round(lerp(7, 1, Math.pow(geoRes, 0.7))));
  const qi = Math.min(n - 1, Math.round(i / step) * step);
  const qj = Math.min(n - 1, Math.round(j / step) * step);
  const raw = data.heights[j * n + i];
  const quant = data.heights[qj * n + qi];
  const blend = clamp((geoRes - 0.15) / 0.85, 0, 1);
  return lerp(quant, raw, blend);
}

/** Update terrain geometry vertices, biome colors, and cutaway skirt walls */
function updateTerrainGeometry(
  topGeom: THREE.BufferGeometry,
  skirtGeom: THREE.BufferGeometry,
  data: TerrainData,
  altitude: number,
  geoRes: number,
  h2o: number
) {
  const n = data.gridSize;
  const altScale = lerp(0.32, 1.85, altitude);
  const waterY = lerp(-0.08, 0.56, h2o) * altScale;

  const posAttr = topGeom.getAttribute('position') as THREE.BufferAttribute;
  const colAttr = topGeom.getAttribute('color') as THREE.BufferAttribute;
  const posArr = posAttr.array as Float32Array;
  const colArr = colAttr.array as Float32Array;

  // Store sampled heights for slope & skirt calculation
  const sampled = new Float32Array(n * n);
  for (let j = 0; j < n; j++) {
    for (let i = 0; i < n; i++) {
      const idx = j * n + i;
      const h = sampleTerrainHeight(data, i, j, geoRes);
      sampled[idx] = h;
      posArr[idx * 3 + 1] = h * altScale;
    }
  }
  posAttr.needsUpdate = true;
  topGeom.computeVertexNormals();

  const normAttr = topGeom.getAttribute('normal') as THREE.BufferAttribute;
  const normArr = normAttr.array as Float32Array;

  const cSubmerged = new THREE.Color('#102a29');
  const cForest = new THREE.Color('#1b3c1b');
  const cMeadow = new THREE.Color('#4f733f');
  const cAlpine = new THREE.Color('#869a74');
  const cRock = new THREE.Color('#5a5f68');
  const cDarkRock = new THREE.Color('#393d45');
  const cSnow = new THREE.Color('#eef5fa');
  const tmp = new THREE.Color();

  for (let j = 0; j < n; j++) {
    for (let i = 0; i < n; i++) {
      const idx = j * n + i;
      const h = sampled[idx];
      const worldY = h * altScale;
      const ny = normArr[idx * 3 + 1];
      const slope = 1 - clamp(ny, 0, 1); // 0 = flat, 1 = vertical

      // Biome elevation gradient
      if (worldY < waterY - 0.02) {
        tmp.copy(cSubmerged).lerp(cForest, clamp((worldY - (waterY - 0.18)) / 0.16, 0, 1));
      } else if (h < 0.28) {
        tmp.copy(cForest).lerp(cMeadow, clamp((h - 0.08) / 0.2, 0, 1));
      } else if (h < 0.56) {
        tmp.copy(cMeadow).lerp(cAlpine, clamp((h - 0.28) / 0.28, 0, 1));
      } else {
        tmp.copy(cAlpine).lerp(cSnow, clamp((h - 0.54) / 0.24, 0, 1));
      }

      // Exposed granite on steep mountain faces
      const rockMask = clamp((slope - 0.14) * 3.1, 0, 1);
      if (rockMask > 0.01) {
        const rockShade = h > 0.55 ? cRock : cDarkRock;
        tmp.lerp(rockShade, rockMask * 0.82);
      }

      // Bright crisp snowcaps on upper peaks & moderate ridges
      const snowThreshold = lerp(0.76, 0.48, altitude);
      const snowMask = clamp((h - snowThreshold) * 3.4 - slope * 1.4, 0, 1);
      if (snowMask > 0.01) {
        tmp.lerp(cSnow, snowMask * 0.92);
      }

      // Subtle moisture darkening right along the shoreline
      const shoreDist = Math.abs(worldY - waterY);
      if (h2o > 0.05 && shoreDist < 0.045) {
        tmp.multiplyScalar(0.84 + (shoreDist / 0.045) * 0.16);
      }

      colArr[idx * 3] = tmp.r;
      colArr[idx * 3 + 1] = tmp.g;
      colArr[idx * 3 + 2] = tmp.b;
    }
  }
  colAttr.needsUpdate = true;

  // Update geological cutaway skirt walls (4 sides)
  const skirtPos = skirtGeom.getAttribute('position') as THREE.BufferAttribute;
  const sArr = skirtPos.array as Float32Array;
  let ptr = 0;

  const writeEdge = (getXY: (k: number) => [number, number, number]) => {
    for (let k = 0; k < n - 1; k++) {
      const [x0, y0, z0] = getXY(k);
      const [x1, y1, z1] = getXY(k + 1);
      const yb = -SKIRT_DEPTH;
      // Two triangles per quad
      sArr[ptr++] = x0; sArr[ptr++] = y0; sArr[ptr++] = z0;
      sArr[ptr++] = x0; sArr[ptr++] = yb; sArr[ptr++] = z0;
      sArr[ptr++] = x1; sArr[ptr++] = y1; sArr[ptr++] = z1;

      sArr[ptr++] = x1; sArr[ptr++] = y1; sArr[ptr++] = z1;
      sArr[ptr++] = x0; sArr[ptr++] = yb; sArr[ptr++] = z0;
      sArr[ptr++] = x1; sArr[ptr++] = yb; sArr[ptr++] = z1;
    }
  };

  const toCoord = (idx: number) => (idx / (n - 1) - 0.5) * BLOCK_SIZE;

  // Front (+Z, j = n - 1)
  writeEdge((k) => [toCoord(k), sampled[(n - 1) * n + k] * altScale, HALF_BLOCK]);
  // Right (+X, i = n - 1)
  writeEdge((k) => [HALF_BLOCK, sampled[(n - 1 - k) * n + (n - 1)] * altScale, toCoord(n - 1 - k)]);
  // Back (-Z, j = 0)
  writeEdge((k) => [toCoord(n - 1 - k), sampled[n - 1 - k] * altScale, -HALF_BLOCK]);
  // Left (-X, i = 0)
  writeEdge((k) => [-HALF_BLOCK, sampled[k * n] * altScale, toCoord(k)]);

  skirtPos.needsUpdate = true;
  skirtGeom.computeVertexNormals();
}

/** Build the 512x512 dynamic CanvasTexture for the DAT 8x8 scan grid */
function drawDatGridCanvas(
  canvas: HTMLCanvasElement,
  data: TerrainData,
  scan: number,
  primaryColor: string,
  scanFillColor: string,
  timeSec: number,
  isOrtho2: boolean
) {
  const ctx = canvas.getContext('2d');
  if (!ctx) return;
  const W = canvas.width;
  const H = canvas.height;
  ctx.clearRect(0, 0, W, H);

  const cells = 8;
  const cellW = W / cells;
  const cellH = H / cells;

  // Invert scan fader feel slightly so higher scan illuminates more cells cleanly
  const threshold = lerp(0.88, 0.14, scan);

  // 1. Fill active cells with diagonal hatch + micro-dot matrix
  for (let cy = 0; cy < cells; cy++) {
    for (let cx = 0; cx < cells; cx++) {
      const idx = cy * cells + cx;
      const val = data.cellMeans[idx] * 0.65 + data.cellMaxes[idx] * 0.35;
      if (val >= threshold) {
        const intensity = clamp((val - threshold) / 0.38, 0.25, 1);
        const x0 = cx * cellW;
        const y0 = cy * cellH;

        ctx.save();
        ctx.beginPath();
        ctx.rect(x0 + 2, y0 + 2, cellW - 4, cellH - 4);
        ctx.clip();

        // Luminous translucent base glow
        ctx.fillStyle = scanFillColor;
        ctx.globalAlpha = (isOrtho2 ? 0.2 : 0.42) * intensity;
        ctx.fillRect(x0 + 1, y0 + 1, cellW - 2, cellH - 2);

        // Crisp glowing diagonal hatch pattern (matches video frames 5, 8, 12, 22!)
        ctx.strokeStyle = scanFillColor;
        ctx.lineWidth = isOrtho2 ? 1.8 : 2.4;
        ctx.globalAlpha = (isOrtho2 ? 0.78 : 0.98) * intensity;
        const spacing = isOrtho2 ? 7 : 6;
        ctx.beginPath();
        for (let d = -cellH; d < cellW + cellH; d += spacing) {
          ctx.moveTo(x0 + d, y0);
          ctx.lineTo(x0 + d - cellH, y0 + cellH);
        }
        ctx.stroke();

        // Bright cell outline
        ctx.strokeStyle = scanFillColor;
        ctx.lineWidth = 1.4;
        ctx.globalAlpha = 0.85 * intensity;
        ctx.strokeRect(x0 + 1.5, y0 + 1.5, cellW - 3, cellH - 3);

        // Secondary cross-dots on high-intensity peak cells
        if (intensity > 0.62) {
          ctx.fillStyle = '#ffffff';
          ctx.globalAlpha = 0.45 * intensity;
          for (let dy = 8; dy < cellH; dy += 12) {
            for (let dx = 8; dx < cellW; dx += 12) {
              ctx.fillRect(x0 + dx, y0 + dy, 2, 2);
            }
          }
        }

        // Tiny telemetry rings inside scanned cells
        const pulse = 0.5 + 0.5 * Math.sin(timeSec * 2.4 + idx * 0.7);
        ctx.strokeStyle = isOrtho2 ? '#ffffff' : primaryColor;
        ctx.lineWidth = 1.4;
        ctx.globalAlpha = 0.5 + pulse * 0.4;
        const dotX = x0 + ((idx * 37) % 40) + 12;
        const dotY = y0 + ((idx * 53) % 40) + 12;
        ctx.beginPath();
        ctx.arc(dotX, dotY, 3.2, 0, Math.PI * 2);
        ctx.stroke();

        ctx.restore();
      }
    }
  }

  // 2. Crisp 8x8 Grid Lines
  ctx.strokeStyle = primaryColor;
  ctx.lineWidth = 1.4;
  ctx.globalAlpha = 0.72;
  ctx.beginPath();
  for (let i = 1; i < cells; i++) {
    const p = i * cellW;
    ctx.moveTo(p, 0);
    ctx.lineTo(p, H);
    ctx.moveTo(0, p);
    ctx.lineTo(W, p);
  }
  ctx.stroke();

  // Outer glowing border
  ctx.lineWidth = 3;
  ctx.globalAlpha = 0.95;
  ctx.strokeRect(1.5, 1.5, W - 3, H - 3);

  // 3. Scattered tactical '+' crosshairs across the grid
  ctx.strokeStyle = scanFillColor;
  ctx.lineWidth = 1.5;
  for (let k = 0; k < 28; k++) {
    const px = (((k * 173 + 29) % 480) + 16);
    const py = (((k * 251 + 47) % 480) + 16);
    const blink = 0.35 + 0.65 * Math.abs(Math.sin(timeSec * 1.4 + k));
    ctx.globalAlpha = blink * 0.85;
    ctx.beginPath();
    ctx.moveTo(px - 4, py);
    ctx.lineTo(px + 4, py);
    ctx.moveTo(px, py - 4);
    ctx.lineTo(px, py + 4);
    ctx.stroke();
  }
}

/** Draw a crisp geometric POI icon on the 2D HUD canvas */
function drawPoiIcon(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  icon: PoiPoint['icon'],
  size: number,
  color: string
) {
  ctx.save();
  ctx.strokeStyle = color;
  ctx.fillStyle = color;
  ctx.lineWidth = 1.3;

  switch (icon) {
    case 'peak':
    case 'triangle':
      ctx.beginPath();
      ctx.moveTo(x, y - size);
      ctx.lineTo(x + size, y + size * 0.8);
      ctx.lineTo(x - size, y + size * 0.8);
      ctx.closePath();
      ctx.stroke();
      break;
    case 'diamond':
      ctx.beginPath();
      ctx.moveTo(x, y - size);
      ctx.lineTo(x + size, y);
      ctx.lineTo(x, y + size);
      ctx.lineTo(x - size, y);
      ctx.closePath();
      ctx.stroke();
      break;
    case 'star':
      ctx.beginPath();
      for (let i = 0; i < 5; i++) {
        const a = -Math.PI / 2 + (i * Math.PI * 2) / 5;
        const r = size;
        const ai = a + Math.PI / 5;
        const ri = size * 0.45;
        if (i === 0) ctx.moveTo(x + Math.cos(a) * r, y + Math.sin(a) * r);
        else ctx.lineTo(x + Math.cos(a) * r, y + Math.sin(a) * r);
        ctx.lineTo(x + Math.cos(ai) * ri, y + Math.sin(ai) * ri);
      }
      ctx.closePath();
      ctx.stroke();
      break;
    case 'hex':
      ctx.beginPath();
      for (let i = 0; i < 6; i++) {
        const a = (i * Math.PI) / 3;
        const px = x + Math.cos(a) * size;
        const py = y + Math.sin(a) * size;
        if (i === 0) ctx.moveTo(px, py);
        else ctx.lineTo(px, py);
      }
      ctx.closePath();
      ctx.stroke();
      break;
    case 'target':
      ctx.beginPath();
      ctx.arc(x, y, size * 0.78, 0, Math.PI * 2);
      ctx.stroke();
      ctx.beginPath();
      ctx.moveTo(x - size * 1.15, y);
      ctx.lineTo(x + size * 1.15, y);
      ctx.moveTo(x, y - size * 1.15);
      ctx.lineTo(x, y + size * 1.15);
      ctx.stroke();
      break;
    case 'circle':
    default:
      ctx.beginPath();
      ctx.arc(x, y, size * 0.8, 0, Math.PI * 2);
      ctx.stroke();
      ctx.beginPath();
      ctx.arc(x, y, size * 0.25, 0, Math.PI * 2);
      ctx.fill();
      break;
  }
  ctx.restore();
}

export const TopoScene: React.FC<TopoSceneProps> = ({
  state,
  zoom,
  onDragOrbit,
  onZoomChange,
}) => {
  const containerRef = useRef<HTMLDivElement>(null);
  const hudCanvasRef = useRef<HTMLCanvasElement>(null);
  const stateRef = useRef<TopoState>(state);
  stateRef.current = state;

  const zoomRef = useRef<number>(zoom);
  zoomRef.current = zoom;

  const onDragRef = useRef(onDragOrbit);
  onDragRef.current = onDragOrbit;

  const onZoomRef = useRef(onZoomChange);
  onZoomRef.current = onZoomChange;

  useEffect(() => {
    const container = containerRef.current;
    const hudCanvas = hudCanvasRef.current;
    if (!container || !hudCanvas) return;

    // 1. Renderer & Scene
    const renderer = new THREE.WebGLRenderer({
      antialias: true,
      alpha: false,
      powerPreference: 'high-performance',
    });
    renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    renderer.setClearColor(0x000000, 1);
    renderer.toneMapping = THREE.ACESFilmicToneMapping;
    renderer.toneMappingExposure = 1.15;
    renderer.domElement.className = 'topo-webgl-canvas';
    container.insertBefore(renderer.domElement, hudCanvas);

    const scene = new THREE.Scene();

    // Cameras (Perspective + Orthographic)
    const perspCamera = new THREE.PerspectiveCamera(34, 1, 0.1, 100);
    const orthoCamera = new THREE.OrthographicCamera(-4, 4, 4, -4, 0.1, 100);

    // Lighting
    const ambient = new THREE.AmbientLight(0x8ba4be, 0.58);
    scene.add(ambient);

    const sunLight = new THREE.DirectionalLight(0xfff5e4, 2.15);
    sunLight.position.set(5, 7, 4);
    scene.add(sunLight);

    const rimLight = new THREE.DirectionalLight(0x5288b8, 0.65);
    rimLight.position.set(-5, 3, -4);
    scene.add(rimLight);

    // Root diorama group
    const rootGroup = new THREE.Group();
    scene.add(rootGroup);

    // 2. Terrain Top Surface Geometry
    const topGeom = new THREE.PlaneGeometry(
      BLOCK_SIZE,
      BLOCK_SIZE,
      GRID_SIZE - 1,
      GRID_SIZE - 1
    );
    topGeom.rotateX(-Math.PI / 2);
    const vertexCount = topGeom.getAttribute('position').count;
    topGeom.setAttribute(
      'color',
      new THREE.BufferAttribute(new Float32Array(vertexCount * 3), 3)
    );

    const terrainMat = new THREE.MeshStandardMaterial({
      vertexColors: true,
      roughness: 0.86,
      metalness: 0.04,
      flatShading: false,
    });
    const terrainMesh = new THREE.Mesh(topGeom, terrainMat);
    rootGroup.add(terrainMesh);

    // 3. Stratified Geological Cutaway Skirt
    const skirtQuadCount = 4 * (GRID_SIZE - 1);
    const skirtGeom = new THREE.BufferGeometry();
    const skirtVerts = new Float32Array(skirtQuadCount * 6 * 3);
    const skirtColors = new Float32Array(skirtQuadCount * 6 * 3);
    const cTopStrata = new THREE.Color('#472019');
    const cBotStrata = new THREE.Color('#240d0a');
    for (let q = 0; q < skirtQuadCount; q++) {
      // Subtle strata banding variation
      const band = 0.88 + 0.12 * Math.sin(q * 0.35);
      const tCol = cTopStrata.clone().multiplyScalar(band);
      const bCol = cBotStrata.clone().multiplyScalar(band);
      const cols = [tCol, bCol, tCol, tCol, bCol, bCol];
      for (let v = 0; v < 6; v++) {
        const idx = (q * 6 + v) * 3;
        skirtColors[idx] = cols[v].r;
        skirtColors[idx + 1] = cols[v].g;
        skirtColors[idx + 2] = cols[v].b;
      }
    }
    skirtGeom.setAttribute('position', new THREE.BufferAttribute(skirtVerts, 3));
    skirtGeom.setAttribute('color', new THREE.BufferAttribute(skirtColors, 3));
    const skirtMat = new THREE.MeshStandardMaterial({
      vertexColors: true,
      roughness: 0.94,
      metalness: 0.02,
      side: THREE.DoubleSide,
    });
    const skirtMesh = new THREE.Mesh(skirtGeom, skirtMat);
    rootGroup.add(skirtMesh);

    // Bottom cap
    const baseCap = new THREE.Mesh(
      new THREE.PlaneGeometry(BLOCK_SIZE, BLOCK_SIZE),
      new THREE.MeshBasicMaterial({ color: 0x160908, side: THREE.DoubleSide })
    );
    baseCap.rotation.x = Math.PI / 2;
    baseCap.position.y = -SKIRT_DEPTH;
    rootGroup.add(baseCap);

    // 4. H2O Glacial Water Plane
    const waterGeom = new THREE.PlaneGeometry(BLOCK_SIZE - 0.02, BLOCK_SIZE - 0.02);
    waterGeom.rotateX(-Math.PI / 2);
    const waterMat = new THREE.MeshPhysicalMaterial({
      color: new THREE.Color('#12c2c6'),
      emissive: new THREE.Color('#075c6e'),
      emissiveIntensity: 0.55,
      roughness: 0.16,
      metalness: 0.08,
      transparent: true,
      opacity: 0.82,
    });
    const waterMesh = new THREE.Mesh(waterGeom, waterMat);
    rootGroup.add(waterMesh);

    // 5. Holographic HUD 3D Group (ISO + DAT + Bounding Cage + Drop-Lines)
    const hudGroup = new THREE.Group();
    rootGroup.add(hudGroup);

    // ISO Contour Plane Group
    const isoGroup = new THREE.Group();
    hudGroup.add(isoGroup);

    const contourMat = new THREE.LineBasicMaterial({
      color: 0xff6a1a,
      transparent: true,
      opacity: 0.82,
      blending: THREE.AdditiveBlending,
      depthWrite: false,
    });
    const contourLines = new THREE.LineSegments(new THREE.BufferGeometry(), contourMat);
    isoGroup.add(contourLines);

    // Subtle secondary contour echo hovering just over terrain
    const groundContourMat = new THREE.LineBasicMaterial({
      color: 0xff6a1a,
      transparent: true,
      opacity: 0.28,
      blending: THREE.AdditiveBlending,
      depthWrite: false,
    });
    const groundContourLines = new THREE.LineSegments(
      new THREE.BufferGeometry(),
      groundContourMat
    );
    hudGroup.add(groundContourLines);

    // ISO square border frame
    const makeSquareBorderGeom = () => {
      const pts = [
        new THREE.Vector3(-HALF_BLOCK, 0, -HALF_BLOCK),
        new THREE.Vector3(HALF_BLOCK, 0, -HALF_BLOCK),
        new THREE.Vector3(HALF_BLOCK, 0, HALF_BLOCK),
        new THREE.Vector3(-HALF_BLOCK, 0, HALF_BLOCK),
        new THREE.Vector3(-HALF_BLOCK, 0, -HALF_BLOCK),
      ];
      return new THREE.BufferGeometry().setFromPoints(pts);
    };

    const frameMat = new THREE.LineBasicMaterial({
      color: 0xff6a1a,
      transparent: true,
      opacity: 0.7,
      blending: THREE.AdditiveBlending,
      depthWrite: false,
    });
    const isoBorder = new THREE.Line(makeSquareBorderGeom(), frameMat);
    isoGroup.add(isoBorder);

    // GEO base glowing border
    const geoBorder = new THREE.Line(makeSquareBorderGeom(), frameMat);
    geoBorder.position.y = -SKIRT_DEPTH;
    hudGroup.add(geoBorder);

    // DAT 8x8 Scan Matrix Plane
    const datCanvas = document.createElement('canvas');
    datCanvas.width = 512;
    datCanvas.height = 512;
    const datTexture = new THREE.CanvasTexture(datCanvas);
    datTexture.anisotropy = 4;

    const datPlaneGeom = new THREE.PlaneGeometry(BLOCK_SIZE, BLOCK_SIZE);
    datPlaneGeom.rotateX(-Math.PI / 2);
    const datPlaneMat = new THREE.MeshBasicMaterial({
      map: datTexture,
      transparent: true,
      opacity: 0.94,
      side: THREE.DoubleSide,
      blending: THREE.AdditiveBlending,
      depthWrite: false,
    });
    const datMesh = new THREE.Mesh(datPlaneGeom, datPlaneMat);
    hudGroup.add(datMesh);

    // Vertical Bounding Cage Struts (4 corners)
    const cageGeom = new THREE.BufferGeometry();
    cageGeom.setAttribute(
      'position',
      new THREE.BufferAttribute(new Float32Array(8 * 3), 3)
    );
    const cageMat = new THREE.LineBasicMaterial({
      color: 0xff6a1a,
      transparent: true,
      opacity: 0.55,
      blending: THREE.AdditiveBlending,
      depthWrite: false,
    });
    const cageLines = new THREE.LineSegments(cageGeom, cageMat);
    hudGroup.add(cageLines);

    // Vertical POI Drop-Lines (from terrain surface up through ISO to DAT)
    const dropGeom = new THREE.BufferGeometry();
    dropGeom.setAttribute(
      'position',
      new THREE.BufferAttribute(new Float32Array(7 * 2 * 3), 3)
    );
    const dropMat = new THREE.LineDashedMaterial({
      color: 0xff9d2e,
      dashSize: 0.08,
      gapSize: 0.06,
      transparent: true,
      opacity: 0.72,
      blending: THREE.AdditiveBlending,
      depthWrite: false,
    });
    const dropLines = new THREE.LineSegments(dropGeom, dropMat);
    hudGroup.add(dropLines);

    // Faint dotted surface trail connecting POIs (visible even when HUD is off)
    const trailGeom = new THREE.BufferGeometry();
    const trailMat = new THREE.LineDashedMaterial({
      color: 0xff5a2a,
      dashSize: 0.06,
      gapSize: 0.06,
      transparent: true,
      opacity: 0.65,
      depthWrite: false,
    });
    const trailLine = new THREE.Line(trailGeom, trailMat);
    rootGroup.add(trailLine);

    // Track cached terrain & contour state to rebuild only when needed
    let currentPresetIdx = -1;
    let terrainData: TerrainData | null = null;
    let contours: ContourSegment[] = [];
    let lastGeoRes = -1;
    let lastAltitude = -1;
    let lastH2o = -1;
    let lastDatRedraw = 0;

    // Smooth animation state
    let animBoot = stateRef.current.bootup ? 1 : 0;
    let animLayer = stateRef.current.layer;
    let animTilt = stateRef.current.tilt;
    let animSpin = stateRef.current.spin;
    let animZoom = zoomRef.current;
    let animOrthoBlend = stateRef.current.orthoMode === 'ortho2' ? 1 : 0;

    const rebuildPreset = (presetIndex: number) => {
      const preset = HUD_PRESETS[presetIndex % HUD_PRESETS.length];
      terrainData = generateTerrainData(preset, GRID_SIZE);
      contours = extractContours(
        terrainData,
        [0.14, 0.24, 0.34, 0.44, 0.54, 0.64, 0.74, 0.84],
        2
      );

      // Update ISO contour geometry
      const segArr = new Float32Array(contours.length * 6);
      for (let k = 0; k < contours.length; k++) {
        const s = contours[k];
        segArr[k * 6] = s.x1 * BLOCK_SIZE;
        segArr[k * 6 + 1] = 0;
        segArr[k * 6 + 2] = s.z1 * BLOCK_SIZE;
        segArr[k * 6 + 3] = s.x2 * BLOCK_SIZE;
        segArr[k * 6 + 4] = 0;
        segArr[k * 6 + 5] = s.z2 * BLOCK_SIZE;
      }
      contourLines.geometry.dispose();
      const newCGeom = new THREE.BufferGeometry();
      newCGeom.setAttribute('position', new THREE.BufferAttribute(segArr, 3));
      contourLines.geometry = newCGeom;

      // Also build terrain-hugging contour echo
      groundContourLines.geometry.dispose();
      const gGeom = new THREE.BufferGeometry();
      gGeom.setAttribute(
        'position',
        new THREE.BufferAttribute(new Float32Array(segArr), 3)
      );
      groundContourLines.geometry = gGeom;

      waterMat.color.set(preset.waterShallow);
      waterMat.emissive.set(preset.waterDeep);

      currentPresetIdx = presetIndex;
      lastGeoRes = -1;
      lastAltitude = -1;
      lastH2o = -1;
    };

    // Pointer drag-to-orbit on 3D canvas
    let dragging = false;
    let prevX = 0;
    let prevY = 0;
    const onPointerDown = (e: PointerEvent) => {
      dragging = true;
      prevX = e.clientX;
      prevY = e.clientY;
      (e.target as HTMLElement).setPointerCapture(e.pointerId);
    };
    const onPointerMove = (e: PointerEvent) => {
      if (!dragging || !onDragRef.current) return;
      const dx = e.clientX - prevX;
      const dy = e.clientY - prevY;
      prevX = e.clientX;
      prevY = e.clientY;
      onDragRef.current(-dx * 0.0022, dy * 0.0028);
    };
    const onPointerUp = () => {
      dragging = false;
    };
    const onWheel = (e: WheelEvent) => {
      e.preventDefault();
      if (!onZoomRef.current) return;
      const factor = Math.exp(-e.deltaY * 0.0014);
      const next = clamp(zoomRef.current * factor, 0.45, 2.4);
      onZoomRef.current(next);
    };

    renderer.domElement.addEventListener('pointerdown', onPointerDown);
    renderer.domElement.addEventListener('pointermove', onPointerMove);
    renderer.domElement.addEventListener('pointerup', onPointerUp);
    renderer.domElement.addEventListener('pointercancel', onPointerUp);
    renderer.domElement.addEventListener('wheel', onWheel, { passive: false });

    // Resize handling
    const handleResize = () => {
      const rect = container.getBoundingClientRect();
      const w = Math.max(1, Math.floor(rect.width));
      const h = Math.max(1, Math.floor(rect.height));
      renderer.setSize(w, h, false);

      const dpr = Math.min(window.devicePixelRatio, 2);
      hudCanvas.width = Math.floor(w * dpr);
      hudCanvas.height = Math.floor(h * dpr);
      hudCanvas.style.width = `${w}px`;
      hudCanvas.style.height = `${h}px`;

      perspCamera.aspect = w / h;
      perspCamera.updateProjectionMatrix();
    };
    handleResize();
    const ro = new ResizeObserver(handleResize);
    ro.observe(container);

    // Helper: project 3D world point to 2D CSS pixel coordinates
    const tmpVec = new THREE.Vector3();
    const projectPoint = (
      x: number,
      y: number,
      z: number,
      cam: THREE.Camera,
      cssW: number,
      cssH: number
    ) => {
      tmpVec.set(x, y, z).project(cam);
      return {
        x: (tmpVec.x * 0.5 + 0.5) * cssW,
        y: (-tmpVec.y * 0.5 + 0.5) * cssH,
        visible: tmpVec.z < 1,
      };
    };

    // Animation Loop
    let rafId = 0;
    const startTime = performance.now();

    const animate = (now: number) => {
      rafId = requestAnimationFrame(animate);
      const timeSec = (now - startTime) * 0.001;
      const st = stateRef.current;
      const preset = HUD_PRESETS[st.presetIndex % HUD_PRESETS.length];
      const colors = getEffectiveColors(st, preset);

      // 1. Rebuild terrain data if preset changed
      if (currentPresetIdx !== st.presetIndex || !terrainData) {
        rebuildPreset(st.presetIndex);
      }
      const data = terrainData!;

      // 2. Smoothly interpolate animation channels
      const targetBoot = st.bootup ? 1 : 0;
      animBoot = lerp(animBoot, targetBoot, 0.1);
      animLayer = lerp(animLayer, st.layer, 0.14);
      animTilt = lerp(animTilt, st.tilt, 0.14);
      animSpin = lerp(animSpin, st.spin, 0.14);
      animZoom = lerp(animZoom, zoomRef.current, 0.16);
      animOrthoBlend = lerp(
        animOrthoBlend,
        st.orthoMode === 'ortho2' ? 1 : 0,
        0.12
      );

      // 3. Update terrain mesh & water if geoRes/altitude/h2o changed
      const altScale = lerp(0.32, 1.85, st.altitude);
      const waterY = lerp(-0.08, 0.56, st.h2o) * altScale;

      if (
        Math.abs(st.geoRes - lastGeoRes) > 0.002 ||
        Math.abs(st.altitude - lastAltitude) > 0.002 ||
        Math.abs(st.h2o - lastH2o) > 0.002
      ) {
        updateTerrainGeometry(
          topGeom,
          skirtGeom,
          data,
          st.altitude,
          st.geoRes,
          st.h2o
        );
        terrainMat.flatShading = st.geoRes < 0.25;
        terrainMat.needsUpdate = true;

        // Update terrain-hugging contour echo heights
        const gPos = groundContourLines.geometry.getAttribute(
          'position'
        ) as THREE.BufferAttribute;
        if (gPos && contours.length > 0) {
          const gArr = gPos.array as Float32Array;
          for (let k = 0; k < contours.length; k++) {
            const elev = contours[k].level * altScale + 0.015;
            gArr[k * 6 + 1] = elev;
            gArr[k * 6 + 4] = elev;
          }
          gPos.needsUpdate = true;
        }

        // Update surface trail connecting POIs
        const trailPts: THREE.Vector3[] = [];
        for (const p of data.pois) {
          const py = Math.max(p.baseHeight * altScale, waterY) + 0.03;
          trailPts.push(new THREE.Vector3(p.nx * BLOCK_SIZE, py, p.nz * BLOCK_SIZE));
        }
        trailGeom.setFromPoints(trailPts);
        trailLine.computeLineDistances();

        lastGeoRes = st.geoRes;
        lastAltitude = st.altitude;
        lastH2o = st.h2o;
      }

      // Update water plane height & visibility
      waterMesh.position.y = waterY;
      waterMesh.visible = st.h2o > 0.04;

      // 4. Update directional SUN lighting
      const sunAz = st.sun * Math.PI * 2 + 0.6;
      const sunEl = lerp(0.38, 1.25, Math.sin(st.sun * Math.PI));
      sunLight.position.set(
        Math.cos(sunAz) * Math.cos(sunEl) * 10,
        Math.sin(sunEl) * 10 + 1.5,
        Math.sin(sunAz) * Math.cos(sunEl) * 10
      );

      // 5. Update Holographic Layers (ISO, DAT, Cage, Drop-lines)
      const effectiveLayer = animLayer * animBoot * (1 - animOrthoBlend * 0.92);
      const isoY = altScale * 0.88 + effectiveLayer * 1.45;
      const datY = altScale * 1.02 + effectiveLayer * 2.95;

      const isHudVisible = animBoot > 0.015;
      hudGroup.visible = isHudVisible;

      if (isHudVisible) {
        const bootOpacity = clamp(animBoot, 0, 1);

        // Update layer heights
        isoGroup.position.y = st.orthoMode === 'ortho2' ? altScale + 0.14 : isoY;
        datMesh.position.y = st.orthoMode === 'ortho2' ? altScale + 0.22 : datY;

        // Update colors
        contourMat.color.set(colors.primary);
        contourMat.opacity = 0.85 * bootOpacity;
        groundContourMat.color.set(colors.primary);
        groundContourMat.opacity = (st.orthoMode === 'ortho2' ? 0.1 : 0.26) * bootOpacity;
        frameMat.color.set(colors.primary);
        frameMat.opacity = 0.72 * bootOpacity;
        cageMat.color.set(colors.primary);
        cageMat.opacity =
          0.55 * bootOpacity * clamp(effectiveLayer * 2.4, 0, 1) * (1 - animOrthoBlend);
        dropMat.color.set(colors.scanFill);
        dropMat.opacity = 0.72 * bootOpacity * (1 - animOrthoBlend);
        datPlaneMat.opacity = 0.94 * bootOpacity;
        trailMat.color.set(colors.poiAccent);

        // Update vertical bounding cage corners
        const cPos = cageGeom.getAttribute('position') as THREE.BufferAttribute;
        const cArr = cPos.array as Float32Array;
        const corners: Array<[number, number]> = [
          [-HALF_BLOCK, -HALF_BLOCK],
          [HALF_BLOCK, -HALF_BLOCK],
          [HALF_BLOCK, HALF_BLOCK],
          [-HALF_BLOCK, HALF_BLOCK],
        ];
        for (let k = 0; k < 4; k++) {
          const [cx, cz] = corners[k];
          cArr[k * 6] = cx;
          cArr[k * 6 + 1] = -SKIRT_DEPTH;
          cArr[k * 6 + 2] = cz;
          cArr[k * 6 + 3] = cx;
          cArr[k * 6 + 4] = datY;
          cArr[k * 6 + 5] = cz;
        }
        cPos.needsUpdate = true;

        // Update POI vertical drop-lines
        const dPos = dropGeom.getAttribute('position') as THREE.BufferAttribute;
        const dArr = dPos.array as Float32Array;
        for (let k = 0; k < data.pois.length && k < 7; k++) {
          const p = data.pois[k];
          const px = p.nx * BLOCK_SIZE;
          const pz = p.nz * BLOCK_SIZE;
          const py = Math.max(p.baseHeight * altScale, waterY) + 0.02;
          dArr[k * 6] = px;
          dArr[k * 6 + 1] = py;
          dArr[k * 6 + 2] = pz;
          dArr[k * 6 + 3] = px;
          dArr[k * 6 + 4] = datY;
          dArr[k * 6 + 5] = pz;
        }
        dPos.needsUpdate = true;
        dropLines.computeLineDistances();

        // Redraw DAT 8x8 scan grid texture (~18fps is plenty for smooth pulses)
        if (now - lastDatRedraw > 55) {
          drawDatGridCanvas(
            datCanvas,
            data,
            st.scan,
            colors.primary,
            colors.scanFill,
            timeSec,
            st.orthoMode === 'ortho2'
          );
          datTexture.needsUpdate = true;
          lastDatRedraw = now;
        }
      }

      // 6. Camera Positioning (Perspective vs ORTHO 1 vs ORTHO 2)
      const rect = container.getBoundingClientRect();
      const cssW = Math.max(1, rect.width);
      const cssH = Math.max(1, rect.height);
      const aspect = cssW / cssH;

      const centerY =
        st.orthoMode === 'ortho2'
          ? 0.4
          : isHudVisible
          ? lerp(0.45, datY * 0.48, clamp(effectiveLayer, 0, 1))
          : altScale * 0.35;

      const yaw =
        st.orthoMode === 'ortho2'
          ? 0
          : animSpin * Math.PI * 2 + Math.PI * 0.25;
      const pitch =
        st.orthoMode === 'ortho2'
          ? Math.PI * 0.499 // Straight top-down
          : lerp(0.32, 1.32, animTilt);

      const baseRadius = isHudVisible ? lerp(10.8, 13.4, effectiveLayer) : 9.6;
      const radius = baseRadius / Math.max(0.35, animZoom);
      const camX = Math.sin(yaw) * Math.cos(pitch) * radius;
      const camY = centerY + Math.sin(pitch) * radius;
      const camZ = Math.cos(yaw) * Math.cos(pitch) * radius;

      let activeCamera: THREE.Camera;

      if (st.orthoMode === 'persp') {
        perspCamera.position.set(camX, camY, camZ);
        perspCamera.lookAt(0, centerY, 0);
        activeCamera = perspCamera;
      } else {
        const baseFrustum =
          st.orthoMode === 'ortho2'
            ? 3.35
            : isHudVisible
            ? lerp(3.4, 4.35, effectiveLayer)
            : 3.2;
        const frustumHalf = baseFrustum / Math.max(0.35, animZoom);
        if (aspect >= 1) {
          orthoCamera.left = -frustumHalf * aspect;
          orthoCamera.right = frustumHalf * aspect;
          orthoCamera.top = frustumHalf;
          orthoCamera.bottom = -frustumHalf;
        } else {
          orthoCamera.left = -frustumHalf;
          orthoCamera.right = frustumHalf;
          orthoCamera.top = frustumHalf / aspect;
          orthoCamera.bottom = -frustumHalf / aspect;
        }
        orthoCamera.updateProjectionMatrix();
        orthoCamera.position.set(camX, camY, camZ);
        if (st.orthoMode === 'ortho2') {
          orthoCamera.up.set(0, 0, -1);
          orthoCamera.lookAt(0, 0, 0);
        } else {
          orthoCamera.up.set(0, 1, 0);
          orthoCamera.lookAt(0, centerY, 0);
        }
        activeCamera = orthoCamera;
      }

      // Render WebGL scene
      renderer.render(scene, activeCamera);

      // 7. Render crisp 2D Projected HUD Overlay (Callouts, Corner Tags, POI Badges)
      const ctx = hudCanvas.getContext('2d');
      if (ctx) {
        const dpr = Math.min(window.devicePixelRatio, 2);
        ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
        ctx.clearRect(0, 0, cssW, cssH);

        // A. Surface POI Icon Badges (always visible on the terrain!)
        for (const p of data.pois) {
          const py = Math.max(p.baseHeight * altScale, waterY) + 0.05;
          const pt = projectPoint(
            p.nx * BLOCK_SIZE,
            py,
            p.nz * BLOCK_SIZE,
            activeCamera,
            cssW,
            cssH
          );
          if (!pt.visible) continue;

          ctx.save();
          ctx.fillStyle = 'rgba(8, 10, 12, 0.86)';
          ctx.strokeStyle = colors.poiAccent;
          ctx.lineWidth = 1.2;
          ctx.fillRect(pt.x - 6, pt.y - 6, 12, 12);
          ctx.strokeRect(pt.x - 6, pt.y - 6, 12, 12);
          drawPoiIcon(ctx, pt.x, pt.y, p.icon, 3.6, colors.poiAccent);
          ctx.restore();
        }

        // B. Full Holographic HUD Callouts & Corner Tags (when BOOTUP is on)
        if (isHudVisible) {
          const alpha = clamp(animBoot, 0, 1);
          ctx.save();
          ctx.globalAlpha = alpha;
          ctx.font = '600 10px "JetBrains Mono", ui-monospace, SFMono-Regular, Menlo, monospace';
          ctx.textBaseline = 'middle';

          const drawCornerTag = (text: string, wx: number, wy: number, wz: number, dx = 0, dy = 0) => {
            const p = projectPoint(wx, wy, wz, activeCamera, cssW, cssH);
            if (!p.visible) return;
            const tw = ctx.measureText(text).width + 10;
            const bx = p.x + dx - tw / 2;
            const by = p.y + dy - 8;

            ctx.save();
            ctx.shadowColor = colors.primary;
            ctx.shadowBlur = 8;
            ctx.fillStyle = 'rgba(0, 0, 0, 0.78)';
            ctx.strokeStyle = colors.primary;
            ctx.lineWidth = 1;
            ctx.fillRect(bx, by, tw, 16);
            ctx.strokeRect(bx, by, tw, 16);
            ctx.fillStyle = colors.primary;
            ctx.fillText(text, bx + 5, by + 8.5);
            ctx.restore();
          };

          if (st.orthoMode === 'ortho2') {
            // Top-down DAT corner tags
            drawCornerTag('DAT', -HALF_BLOCK, altScale + 0.22, -HALF_BLOCK, -16, -14);
            drawCornerTag('DAT', HALF_BLOCK, altScale + 0.22, HALF_BLOCK, 16, 14);
          } else {
            // 3D stacked layer corner tags: GEO, ISO, DAT
            drawCornerTag('GEO', HALF_BLOCK, -SKIRT_DEPTH, HALF_BLOCK, 0, 14);
            drawCornerTag('ISO', HALF_BLOCK, isoY, -HALF_BLOCK, 18, 0);
            drawCornerTag('DAT', -HALF_BLOCK, datY, -HALF_BLOCK, -18, -8);
          }

          // C. POI Curved Leader Lines & Elevation Readouts (with collision avoidance)
          const elevBaseMeters = lerp(1800, 6200, st.altitude);
          const anchorY = st.orthoMode === 'ortho2' ? altScale + 0.22 : datY;
          const mapCenter = projectPoint(0, anchorY, 0, activeCamera, cssW, cssH);
          const edgeCorner = projectPoint(
            HALF_BLOCK,
            anchorY,
            0,
            activeCamera,
            cssW,
            cssH
          );
          const halfPx = Math.max(80, Math.hypot(edgeCorner.x - mapCenter.x, edgeCorner.y - mapCenter.y));

          interface PlacedLabel {
            p: PoiPoint;
            labelText: string;
            ax: number;
            ay: number;
            tx: number;
            ty: number;
            pillW: number;
            pillH: number;
          }

          const placed: PlacedLabel[] = [];
          for (let k = 0; k < data.pois.length; k++) {
            const p = data.pois[k];
            const meters = Math.round(p.baseHeight * elevBaseMeters + 420);
            const labelText = `${p.label} ${meters}m`;
            const anchor = projectPoint(
              p.nx * BLOCK_SIZE,
              anchorY,
              p.nz * BLOCK_SIZE,
              activeCamera,
              cssW,
              cssH
            );
            if (!anchor.visible) continue;

            const textW = ctx.measureText(labelText).width;
            const pillW = textW + 22;
            const pillH = 18;

            let tx: number;
            let ty: number;

            if (st.orthoMode === 'ortho2') {
              const outDist = halfPx * 1.24 + (k % 2) * 20;
              const ang = Math.atan2(anchor.y - mapCenter.y, anchor.x - mapCenter.x);
              tx = mapCenter.x + Math.cos(ang) * outDist;
              ty = mapCenter.y + Math.sin(ang) * outDist;
            } else {
              // Fan labels cleanly outward & upward into the black space above/around the DAT cube
              const dx = anchor.x - mapCenter.x;
              const side = dx >= 0 ? 1 : -1;
              if (p.icon === 'peak') {
                tx = anchor.x + side * 18;
                ty = mapCenter.y - halfPx * 0.92 - 42;
              } else {
                const fanAngle = Math.atan2(anchor.y - mapCenter.y, anchor.x - mapCenter.x);
                const pushX = Math.cos(fanAngle) * (halfPx * 0.58 + 38);
                const riseY = 46 + (k % 3) * 24;
                tx = anchor.x + pushX;
                ty = Math.min(anchor.y - riseY, mapCenter.y - halfPx * 0.25 - (k % 3) * 26);
              }
            }

            tx = clamp(tx, pillW / 2 + 12, cssW - pillW / 2 - 12);
            ty = clamp(ty, 46, cssH - 22);

            placed.push({
              p,
              labelText,
              ax: anchor.x,
              ay: anchor.y,
              tx,
              ty,
              pillW,
              pillH,
            });
          }

          // Iterative 2D bounding-box repulsion so labels NEVER overlap
          for (let iter = 0; iter < 16; iter++) {
            for (let i = 0; i < placed.length; i++) {
              for (let j = i + 1; j < placed.length; j++) {
                const a = placed[i];
                const b = placed[j];
                const minDx = (a.pillW + b.pillW) * 0.5 + 8;
                const minDy = (a.pillH + b.pillH) * 0.5 + 7;
                const dx = b.tx - a.tx;
                const dy = b.ty - a.ty;
                if (Math.abs(dx) < minDx && Math.abs(dy) < minDy) {
                  const overlapY = minDy - Math.abs(dy);
                  const pushY = (dy >= 0 ? 1 : -1) * (overlapY * 0.55 + 1);
                  a.ty = clamp(a.ty - pushY, 46, cssH - 22);
                  b.ty = clamp(b.ty + pushY, 46, cssH - 22);

                  const overlapX = minDx - Math.abs(dx);
                  if (overlapX > 0 && overlapY < 6) {
                    const pushX = (dx >= 0 ? 1 : -1) * (overlapX * 0.35);
                    a.tx = clamp(a.tx - pushX, a.pillW / 2 + 12, cssW - a.pillW / 2 - 12);
                    b.tx = clamp(b.tx + pushX, b.pillW / 2 + 12, cssW - b.pillW / 2 - 12);
                  }
                }
              }
            }
          }

          // Draw curved leader arcs and crisp telemetry tags
          for (const item of placed) {
            const { p, labelText, ax, ay, tx, ty, pillW, pillH } = item;
            const cx = st.orthoMode === 'ortho2' ? (ax + tx) * 0.5 : ax + (tx - ax) * 0.18;
            const cy = st.orthoMode === 'ortho2' ? (ay + ty) * 0.5 : ty + (ay - ty) * 0.15;

            ctx.save();
            ctx.strokeStyle = colors.callout;
            ctx.shadowColor = colors.callout;
            ctx.shadowBlur = 6;
            ctx.lineWidth = 1.05;
            ctx.beginPath();
            ctx.moveTo(ax, ay);
            ctx.quadraticCurveTo(cx, cy, tx, ty);
            ctx.stroke();

            // Glowing anchor node dot on DAT plane
            ctx.fillStyle = colors.callout;
            ctx.beginPath();
            ctx.arc(ax, ay, 2.3, 0, Math.PI * 2);
            ctx.fill();

            // Telemetry tag pill
            const pillX = tx - pillW / 2;
            const pillY = ty - pillH / 2;

            ctx.fillStyle = 'rgba(0, 0, 0, 0.78)';
            ctx.strokeStyle = colors.callout;
            ctx.lineWidth = 0.9;
            ctx.fillRect(pillX, pillY, pillW, pillH);
            ctx.strokeRect(pillX, pillY, pillW, pillH);

            drawPoiIcon(ctx, pillX + 9, ty, p.icon, 3.5, colors.callout);
            ctx.fillStyle = colors.callout;
            ctx.fillText(labelText, pillX + 17, ty + 0.5);
            ctx.restore();
          }

          ctx.restore();
        }
      }
    };

    rafId = requestAnimationFrame(animate);

    return () => {
      cancelAnimationFrame(rafId);
      ro.disconnect();
      renderer.domElement.removeEventListener('pointerdown', onPointerDown);
      renderer.domElement.removeEventListener('pointermove', onPointerMove);
      renderer.domElement.removeEventListener('pointerup', onPointerUp);
      renderer.domElement.removeEventListener('pointercancel', onPointerUp);
      renderer.domElement.removeEventListener('wheel', onWheel);
      renderer.dispose();
      topGeom.dispose();
      skirtGeom.dispose();
      waterGeom.dispose();
      datPlaneGeom.dispose();
      datTexture.dispose();
      if (renderer.domElement.parentNode === container) {
        container.removeChild(renderer.domElement);
      }
    };
  }, []);

  return (
    <div className="topo-viewport" ref={containerRef}>
      <canvas className="topo-hud-canvas" ref={hudCanvasRef} />
    </div>
  );
};
