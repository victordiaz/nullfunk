import { FM_MIN, GENRE_BPM, GENRE_BY_SLUG } from './genres';
import { createDefaultWorldState, radio } from './store';
import { MINIMAL_LAYOUTS } from './minimal';
import type {
  LayoutName,
  ModelActivity,
  ModelPhase,
  Palette,
  PaletteName,
  RadioControls,
  RadioSnapshot,
  TransportState,
  WorldState,
} from './types';

/**
 * The NF-01 OLED display. The 2048 × 448 canvas maps 1:1 onto the 217 × 47 mm
 * hardware screen (~9.4 px/mm) and renders identically in both the 3D Web
 * viewer and the offline Android WebView faceplate.
 */
export const SCREEN_W = 2048;
export const SCREEN_H = 448;

const TOP_BAR_H = 46;
const BG_COLOR = '#050607';

// ── Cohesive NF-01 Instrument Palettes ─────────────────────────────────────
export const PALETTES: Record<PaletteName, Palette> = {
  // monochrome ink with one accent: signal orange (the brand accent)
  Signal: {
    main: '#f2efe9',
    dim: '#77746f',
    ghost: '#1a1a19',
    text: '#f2efe9',
    label: '#8b8780',
    accentA: '#ff6b2c',
    accentB: '#bdbab4',
  },

  'NF-01 Amber': {
    main: '#ffb02e',
    dim: '#8a5812',
    ghost: '#1f1507',
    text: '#fff1d6',
    label: '#8c7a62',
    accentA: '#ff5c28',
    accentB: '#45ff80',
  },
  'Phosphor Green': {
    main: '#45ff80',
    dim: '#1b7a3d',
    ghost: '#091f12',
    text: '#e2f7e9',
    label: '#6f8778',
    accentA: '#ffb02e',
    accentB: '#4dd4ff',
  },
  'Ice Telemetry': {
    main: '#8cd4ff',
    dim: '#2f6587',
    ghost: '#0b1824',
    text: '#edf7ff',
    label: '#6c8599',
    accentA: '#ffb02e',
    accentB: '#5ef2c8',
  },
  'VFD Cyan': {
    main: '#3ef5e4',
    dim: '#13736b',
    ghost: '#071f1e',
    text: '#dcfffc',
    label: '#65918d',
    accentA: '#ff52c8',
    accentB: '#70ff99',
  },
  'Alert Red': {
    main: '#ff3b30',
    dim: '#7a1914',
    ghost: '#210706',
    text: '#ffe0dd',
    label: '#99605b',
    accentA: '#ffb02e',
    accentB: '#ff8a80',
  },
  'Paper Mono': {
    main: '#f2f2ee',
    dim: '#787874',
    ghost: '#1a1a19',
    text: '#ffffff',
    label: '#8c8c88',
    accentA: '#ffb02e',
    accentB: '#a8b0b8',
  },
};

const DIGITS = "'Orbitron', 'DIN Alternate', 'Bahnschrift', sans-serif";
const UI = "'DIN Alternate', 'DIN Condensed', 'Helvetica Neue', system-ui, sans-serif";
const MONO = "'SF Mono', ui-monospace, Menlo, Monaco, 'Cascadia Mono', monospace";

let fontReady = false;
let fontPromise: Promise<boolean> | null = null;

/**
 * Load the Orbitron display font safely in both Vite apps and offline Android WebViews.
 * Never throws: falls back gracefully to system sans-serif if unavailable.
 */
export async function loadScreenFont(fontUrl?: string): Promise<boolean> {
  if (fontReady) return true;
  if (fontPromise) return fontPromise;
  fontPromise = (async () => {
    try {
      if (typeof FontFace === 'undefined' || typeof document === 'undefined' || !document.fonts) {
        return false;
      }
      const base =
        typeof import.meta !== 'undefined' &&
        (import.meta as { env?: { BASE_URL?: string } }).env?.BASE_URL
          ? (import.meta as { env?: { BASE_URL?: string } }).env!.BASE_URL!
          : './';
      const resolvedUrl = fontUrl ?? `${base}fonts/Orbitron.ttf`;
      const face = new FontFace('Orbitron', `url(${resolvedUrl})`, { weight: '400 900' });
      await face.load();
      document.fonts.add(face);
      // IBM Plex for the minimal visualizers (optional: falls back to system fonts)
      for (const [family, file, weight] of [
        ['IBM Plex Sans', 'IBMPlexSans-Light.ttf', '300'],
        ['IBM Plex Sans', 'IBMPlexSans-Regular.ttf', '400'],
        ['IBM Plex Mono', 'IBMPlexMono-Regular.ttf', '400'],
      ] as const) {
        const extra = new FontFace(family, `url(${resolvedUrl.replace(/Orbitron\.ttf$/, file)})`, { weight });
        extra.load().then((f) => document.fonts.add(f)).catch(() => undefined);
      }
      fontReady = true;
      return true;
    } catch {
      fontPromise = null;
      return false;
    }
  })();
  return fontPromise;
}

// ── Shared Types & Helpers ─────────────────────────────────────────────────
type Ctx = CanvasRenderingContext2D;

interface Frame {
  ctx: Ctx;
  s: RadioSnapshot;
  c: RadioControls;
  t: number;
  p: Palette;
  w: WorldState;
  m: ModelActivity;
}

const DEFAULT_WORLD = createDefaultWorldState();

let transportState: TransportState = { playing: true, recording: false };
export function setTransportState(t: TransportState) {
  transportState = t;
}

function isModelActive(phase: ModelPhase): boolean {
  return (
    phase === 'loading' || phase === 'thinking' || phase === 'generating' || phase === 'applying'
  );
}

function phaseLabel(m: ModelActivity): string {
  switch (m.phase) {
    case 'loading':
      return 'LOADING 0.8B';
    case 'thinking':
      return 'AI THINKING';
    case 'generating':
      return 'GENERATING';
    case 'applying':
      return 'APPLYING';
    case 'fallback':
      return 'OFFLINE BRAIN';
    case 'error':
      return 'AI ERROR';
    case 'idle':
      return m.backend.toUpperCase() || 'IDLE';
    default:
      return m.backend.toUpperCase() || 'READY';
  }
}

function formatElapsed(startedAtMs?: number): string {
  if (!startedAtMs) return '';
  const sec = Math.max(0, (Date.now() - startedAtMs) / 1000);
  return `${sec.toFixed(1)}s`;
}

function clearObsidian(ctx: Ctx, drawGrid = true) {
  ctx.globalAlpha = 1;
  ctx.fillStyle = BG_COLOR;
  ctx.fillRect(0, 0, SCREEN_W, SCREEN_H);
  if (!drawGrid) return;

  ctx.strokeStyle = 'rgba(255, 255, 255, 0.028)';
  ctx.lineWidth = 1;
  ctx.beginPath();
  for (let x = 64; x < SCREEN_W; x += 64) {
    ctx.moveTo(x + 0.5, TOP_BAR_H);
    ctx.lineTo(x + 0.5, SCREEN_H);
  }
  for (let y = TOP_BAR_H + 48; y < SCREEN_H; y += 48) {
    ctx.moveTo(0, y + 0.5);
    ctx.lineTo(SCREEN_W, y + 0.5);
  }
  ctx.stroke();
}

function drawPanelFrame(
  ctx: Ctx,
  p: Palette,
  x: number,
  y: number,
  w: number,
  h: number,
  corners = true,
) {
  ctx.fillStyle = 'rgba(11, 13, 17, 0.72)';
  ctx.fillRect(x, y, w, h);

  ctx.strokeStyle = p.dim;
  ctx.globalAlpha = 0.35;
  ctx.lineWidth = 1;
  ctx.strokeRect(x + 0.5, y + 0.5, w - 1, h - 1);
  ctx.globalAlpha = 1;

  if (!corners) return;
  const c = 11;
  ctx.strokeStyle = p.main;
  ctx.globalAlpha = 0.8;
  ctx.lineWidth = 1.5;
  ctx.beginPath();
  // Top-left
  ctx.moveTo(x, y + c);
  ctx.lineTo(x, y);
  ctx.lineTo(x + c, y);
  // Top-right
  ctx.moveTo(x + w - c, y);
  ctx.lineTo(x + w, y);
  ctx.lineTo(x + w, y + c);
  // Bottom-left
  ctx.moveTo(x, y + h - c);
  ctx.lineTo(x, y + h);
  ctx.lineTo(x + c, y + h);
  // Bottom-right
  ctx.moveTo(x + w - c, y + h);
  ctx.lineTo(x + w, y + h);
  ctx.lineTo(x + w, y + h - c);
  ctx.stroke();
  ctx.globalAlpha = 1;
}

function fitText(ctx: Ctx, text: string, maxW: number, size: number, font: string, weight = '') {
  ctx.font = `${weight} ${size}px ${font}`.trim();
  const w = ctx.measureText(text).width;
  if (w > maxW && w > 0) {
    ctx.font = `${weight} ${Math.max(12, Math.floor((size * maxW) / w))}px ${font}`.trim();
  }
}

function truncateText(ctx: Ctx, text: string, maxW: number): string {
  if (ctx.measureText(text).width <= maxW) return text;
  let end = text.length;
  while (end > 1 && ctx.measureText(`${text.slice(0, end)}…`).width > maxW) {
    end--;
  }
  return `${text.slice(0, end)}…`;
}

function wrapLines(ctx: Ctx, text: string, maxW: number, maxLines: number): string[] {
  const words = text.trim().split(/\s+/);
  const lines: string[] = [];
  let cur = '';
  for (const word of words) {
    const test = cur ? `${cur} ${word}` : word;
    if (ctx.measureText(test).width <= maxW) {
      cur = test;
    } else {
      if (cur) lines.push(cur);
      cur = word;
      if (lines.length === maxLines - 1) break;
    }
  }
  if (cur && lines.length < maxLines) {
    lines.push(truncateText(ctx, cur, maxW));
  }
  return lines;
}

function formatTimeOfDay(tod: WorldState['time_of_day']): string {
  switch (tod) {
    case 'Dawn':
      return 'DAWN';
    case 'AshDay':
      return 'ASHDAY';
    case 'Dusk':
      return 'DUSK';
    default:
      return 'MIDNIGHT';
  }
}

function formatWeatherShort(weather: WorldState['weather']): string {
  switch (weather) {
    case 'AshRain':
      return 'ASHRAIN';
    case 'DustWind':
      return 'DUSTWIND';
    case 'IonosphereStorm':
      return 'IONSTORM';
    default:
      return 'CLEAR';
  }
}

function genreLabel(slug: RadioSnapshot['current_genre']): string {
  return (GENRE_BY_SLUG[slug]?.displayName ?? slug.replace(/-/g, ' ')).toUpperCase();
}

function genreBpm(s: RadioSnapshot): number {
  return Math.round(s.bpm ?? GENRE_BPM[s.current_genre] ?? 124);
}

function waveRms(wave: number[]): number {
  if (!wave.length) return 0;
  let sum = 0;
  for (let i = 0; i < wave.length; i++) sum += wave[i] * wave[i];
  return Math.min(1, Math.sqrt(sum / wave.length) * 1.8);
}

function hbar(
  ctx: Ctx,
  p: Palette,
  x: number,
  y: number,
  w: number,
  h: number,
  v: number,
  color = p.main,
) {
  ctx.fillStyle = p.ghost;
  ctx.fillRect(x, y, w, h);
  ctx.fillStyle = color;
  ctx.fillRect(x, y, Math.max(0, Math.min(1, v)) * w, h);
}

function drawVerticalVu(
  ctx: Ctx,
  p: Palette,
  x: number,
  y: number,
  w: number,
  h: number,
  levelL: number,
  levelR: number,
) {
  const segs = 22;
  const labelH = 22;
  const meterH = h - labelH;
  const segH = meterH / segs;
  const colW = Math.floor((w - 8) / 2);

  const cols: Array<[number, number, string]> = [
    [x, levelL, 'L'],
    [x + colW + 8, levelR, 'R'],
  ];

  for (const [cx, val, tag] of cols) {
    const lit = Math.round(Math.max(0, Math.min(1, val)) * segs);
    for (let k = 0; k < segs; k++) {
      const sy = y + meterH - (k + 1) * segH + 2;
      if (k < lit) {
        ctx.fillStyle = k > segs * 0.82 ? p.accentA : k > segs * 0.64 ? p.accentB : p.main;
      } else {
        ctx.fillStyle = p.ghost;
      }
      ctx.fillRect(cx, sy, colW, Math.max(2, segH - 3));
    }
    ctx.fillStyle = p.label;
    ctx.font = `700 15px ${MONO}`;
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillText(tag, cx + colW / 2, y + h - 9);
  }
  ctx.textAlign = 'left';
}

function drawScopeTraces(
  ctx: Ctx,
  p: Palette,
  wave: number[],
  x: number,
  y: number,
  w: number,
  h: number,
) {
  // Inner scope frame & graticule
  ctx.fillStyle = '#040506';
  ctx.fillRect(x, y, w, h);
  ctx.strokeStyle = p.ghost;
  ctx.lineWidth = 1;
  ctx.strokeRect(x + 0.5, y + 0.5, w - 1, h - 1);

  ctx.beginPath();
  ctx.moveTo(x, y + h / 2);
  ctx.lineTo(x + w, y + h / 2);
  for (let i = 1; i < 8; i++) {
    const gx = x + (w * i) / 8;
    ctx.moveTo(gx, y);
    ctx.lineTo(gx, y + h);
  }
  ctx.stroke();

  if (!wave.length) return;
  const traces: [string, number, number, number][] = [
    [p.dim, 0.55, 14, 1.5],
    [p.accentB, 0.78, 6, 2],
    [p.main, 1, 0, 2.5],
  ];
  ctx.lineJoin = 'round';
  for (const [color, amp, shift, lw] of traces) {
    ctx.strokeStyle = color;
    ctx.lineWidth = lw;
    ctx.beginPath();
    for (let i = 0; i < wave.length; i++) {
      const v = wave[(i + shift) % wave.length] * amp;
      const px = x + (i / Math.max(1, wave.length - 1)) * w;
      const py = y + h / 2 - v * (h * 0.44);
      if (i === 0) ctx.moveTo(px, py);
      else ctx.lineTo(px, py);
    }
    ctx.stroke();
  }
}

function staticSnow(f: Frame) {
  const { ctx, s, p } = f;
  if (s.radio_static <= 0.28) return;
  const n = Math.floor((s.radio_static - 0.2) * 750);
  ctx.fillStyle = p.dim;
  for (let i = 0; i < n; i++) {
    ctx.globalAlpha = Math.random() * s.radio_static * 0.7;
    ctx.fillRect(Math.random() * SCREEN_W, TOP_BAR_H + Math.random() * (SCREEN_H - TOP_BAR_H), 2, 2);
  }
  ctx.globalAlpha = 1;
}

// ── Consistent Top Status Bar (Every Layout, height 46px) ──────────────────
function drawTopStatusBar(f: Frame) {
  const { ctx, s, t, p, w, m } = f;
  ctx.save();
  ctx.globalAlpha = 1;

  // Bar background
  ctx.fillStyle = '#080a0d';
  ctx.fillRect(0, 0, SCREEN_W, TOP_BAR_H);

  // Bottom 1px hairline
  ctx.fillStyle = p.dim;
  ctx.globalAlpha = 0.45;
  ctx.fillRect(0, TOP_BAR_H - 1, SCREEN_W, 1);
  ctx.globalAlpha = 1;

  const cy = TOP_BAR_H / 2;
  ctx.textBaseline = 'middle';

  // ── Left: NF-01 badge + GENRE pill + BPM · KEY · SECTION · BAR ──
  ctx.fillStyle = p.main;
  ctx.fillRect(18, 10, 74, 26);
  ctx.fillStyle = BG_COLOR;
  ctx.font = `800 17px ${DIGITS}`;
  ctx.textAlign = 'center';
  ctx.fillText('NF-01', 55, cy + 1);

  const gText = genreLabel(s.current_genre);
  ctx.font = `700 16px ${MONO}`;
  const gW = Math.min(240, ctx.measureText(gText).width + 24);
  const gX = 104;
  ctx.fillStyle = p.ghost;
  ctx.fillRect(gX, 10, gW, 26);
  ctx.strokeStyle = p.main;
  ctx.lineWidth = 1;
  ctx.strokeRect(gX + 0.5, 10.5, gW - 1, 25);
  ctx.fillStyle = p.main;
  ctx.textAlign = 'left';
  ctx.fillText(truncateText(ctx, gText, gW - 18), gX + 12, cy + 1);

  const metaX = gX + gW + 16;
  const barNum = Number.isFinite(s.bar_counter) ? Math.max(0, Math.floor(s.bar_counter)) : 0;
  const barStr = String(barNum).padStart(3, '0');
  const keyStr = (s.current_key || 'F minor').toUpperCase();
  const secStr = (s.section_name || 'GROOVE').toUpperCase();
  const metaStr = `${genreBpm(s)} BPM · ${keyStr} · ${secStr} · BAR ${barStr}`;
  ctx.fillStyle = p.text;
  ctx.font = `16px ${MONO}`;
  ctx.fillText(truncateText(ctx, metaStr, 950 - metaX), metaX, cy + 1);

  // ── Center-Right: Live AI Model Activity Beacon ──
  const active = isModelActive(m.phase);
  const beaconX = 968;
  const beaconW = 472;
  ctx.fillStyle = '#0c0f14';
  ctx.fillRect(beaconX, 9, beaconW, 28);
  ctx.strokeStyle =
    m.phase === 'error' ? '#ff3b30' : active ? p.accentA : m.phase === 'fallback' ? p.dim : p.main;
  ctx.globalAlpha = active ? 0.9 : 0.45;
  ctx.lineWidth = 1;
  ctx.strokeRect(beaconX + 0.5, 9.5, beaconW - 1, 27);
  ctx.globalAlpha = 1;

  let cursorX = beaconX + 14;
  if (active) {
    // Pulsing dot
    const pulse = 0.45 + 0.55 * (0.5 + 0.5 * Math.sin(t * 9));
    ctx.fillStyle = p.accentA;
    ctx.globalAlpha = pulse;
    ctx.beginPath();
    ctx.arc(cursorX + 4, cy, 4.5, 0, Math.PI * 2);
    ctx.fill();
    ctx.globalAlpha = 1;
    cursorX += 16;

    // 5-bar activity equalizer
    for (let i = 0; i < 5; i++) {
      const h = 4 + Math.round((0.5 + 0.5 * Math.sin(t * 11 + i * 1.15)) * 12);
      ctx.fillStyle = i % 2 === 0 ? p.main : p.accentA;
      ctx.fillRect(cursorX + i * 5, cy - h / 2, 3, h);
    }
    cursorX += 32;

    const lbl = phaseLabel(m);
    ctx.fillStyle = p.text;
    ctx.font = `700 15px ${MONO}`;
    ctx.fillText(lbl, cursorX, cy + 1);
    cursorX += ctx.measureText(lbl).width + 12;

    const elapsed = formatElapsed(m.startedAtMs);
    if (elapsed) {
      ctx.fillStyle = p.accentA;
      ctx.font = `700 15px ${MONO}`;
      ctx.fillText(elapsed, cursorX, cy + 1);
      cursorX += ctx.measureText(elapsed).width + 10;
    }

    const avail = beaconX + beaconW - 10 - cursorX;
    if (avail > 40 && m.detail) {
      ctx.fillStyle = p.label;
      ctx.font = `14px ${MONO}`;
      ctx.fillText(truncateText(ctx, m.detail, avail), cursorX, cy + 1);
    }

    // Animated scan progress bar along top bar bottom edge
    const scanW = 340;
    const scanPos = ((t * 480) % (SCREEN_W + scanW)) - scanW;
    const grad = ctx.createLinearGradient(scanPos, 0, scanPos + scanW, 0);
    grad.addColorStop(0, 'rgba(0,0,0,0)');
    grad.addColorStop(0.5, p.accentA);
    grad.addColorStop(0.85, p.main);
    grad.addColorStop(1, 'rgba(0,0,0,0)');
    ctx.fillStyle = grad;
    ctx.fillRect(0, TOP_BAR_H - 2, SCREEN_W, 2);
  } else if (m.phase === 'ready') {
    ctx.fillStyle = p.main;
    ctx.beginPath();
    ctx.arc(cursorX + 4, cy, 4.5, 0, Math.PI * 2);
    ctx.fill();
    cursorX += 16;

    const latStr =
      typeof m.lastLatencyMs === 'number' ? ` · ${(m.lastLatencyMs / 1000).toFixed(1)}s` : '';
    const txt = `${m.backend.toUpperCase()}${latStr}`;
    ctx.fillStyle = p.main;
    ctx.font = `700 15px ${MONO}`;
    ctx.fillText(txt, cursorX, cy + 1);
    cursorX += ctx.measureText(txt).width + 12;

    const avail = beaconX + beaconW - 10 - cursorX;
    if (avail > 50) {
      ctx.fillStyle = p.label;
      ctx.font = `14px ${MONO}`;
      ctx.fillText(truncateText(ctx, m.modelName, avail), cursorX, cy + 1);
    }
  } else if (m.phase === 'fallback') {
    // Hollow diamond
    ctx.strokeStyle = p.accentA;
    ctx.lineWidth = 1.6;
    ctx.beginPath();
    ctx.moveTo(cursorX + 5, cy - 5);
    ctx.lineTo(cursorX + 10, cy);
    ctx.lineTo(cursorX + 5, cy + 5);
    ctx.lineTo(cursorX, cy);
    ctx.closePath();
    ctx.stroke();
    cursorX += 18;

    ctx.fillStyle = p.accentA;
    ctx.font = `700 15px ${MONO}`;
    ctx.fillText('OFFLINE BRAIN', cursorX, cy + 1);
    cursorX += 136;
    const avail = beaconX + beaconW - 10 - cursorX;
    if (avail > 40) {
      ctx.fillStyle = p.label;
      ctx.font = `14px ${MONO}`;
      ctx.fillText(truncateText(ctx, m.detail || 'Heuristic director', avail), cursorX, cy + 1);
    }
  } else if (m.phase === 'error') {
    ctx.fillStyle = '#ff3b30';
    ctx.font = `700 16px ${MONO}`;
    ctx.fillText('▲', cursorX, cy + 1);
    cursorX += 20;
    ctx.fillText(
      truncateText(ctx, `ERR: ${m.detail || 'Inference failed'}`, beaconW - 40),
      cursorX,
      cy + 1,
    );
  } else {
    ctx.fillStyle = p.dim;
    ctx.beginPath();
    ctx.arc(cursorX + 4, cy, 4, 0, Math.PI * 2);
    ctx.fill();
    cursorX += 16;
    ctx.fillStyle = p.label;
    ctx.font = `15px ${MONO}`;
    ctx.fillText(truncateText(ctx, `${m.backend.toUpperCase()} · ${m.modelName}`, beaconW - 36), cursorX, cy + 1);
  }

  // ── Far Right: WorldState telemetry + REC / STOP / LIVE ──
  const rightEdge = SCREEN_W - 18;
  ctx.textAlign = 'right';
  let transportW = 86;
  if (transportState.recording) {
    const blink = Math.sin(t * 7) > -0.25;
    ctx.fillStyle = '#ff3b30';
    ctx.font = `700 16px ${MONO}`;
    ctx.fillText('REC', rightEdge, cy + 1);
    if (blink) {
      ctx.beginPath();
      ctx.arc(rightEdge - 42, cy, 5, 0, Math.PI * 2);
      ctx.fill();
    }
    transportW = 68;
  } else if (!transportState.playing) {
    ctx.fillStyle = p.label;
    ctx.font = `700 16px ${MONO}`;
    ctx.fillText('■ STOP', rightEdge, cy + 1);
    transportW = 74;
  } else {
    ctx.fillStyle = p.main;
    ctx.font = `700 15px ${MONO}`;
    ctx.fillText('● LIVE', rightEdge, cy + 1);
    transportW = 72;
  }

  const worldStr = `${formatTimeOfDay(w.time_of_day)} / ${formatWeatherShort(w.weather)} · BAT ${w.battery_pct}% · KP ${w.solar_kp}`;
  ctx.fillStyle = p.label;
  ctx.font = `15px ${MONO}`;
  ctx.fillText(worldStr, rightEdge - transportW - 14, cy + 1);

  ctx.restore();
}

// ── Reusable 3D Perspective Wireframe Terrain / Waveform Mesh ──────────────
const WF_COLS = 16;
const WF_ROWS = 10;
const wfProjX = new Float32Array(WF_COLS * WF_ROWS);
const wfProjY = new Float32Array(WF_COLS * WF_ROWS);
const wfHeight = new Float32Array(WF_COLS * WF_ROWS);

export function drawMiniWireframe(
  ctx: Ctx,
  s: RadioSnapshot,
  t: number,
  p: Palette,
  x: number,
  y: number,
  w: number,
  h: number,
) {
  ctx.save();
  drawPanelFrame(ctx, p, x, y, w, h, true);

  // Clip inner viewport
  ctx.beginPath();
  ctx.rect(x + 2, y + 2, w - 4, h - 4);
  ctx.clip();

  const wave = s.scope_wave;
  const wLen = wave.length;
  const energy = Math.max(0.08, Math.min(1, s.energy));
  const rms = waveRms(wave);
  const meterAvg = (s.meter_l + s.meter_r) * 0.5;

  // Subtle horizon grid line
  const horizonY = y + h * 0.3;
  ctx.strokeStyle = p.ghost;
  ctx.lineWidth = 1;
  ctx.beginPath();
  ctx.moveTo(x + 10, horizonY);
  ctx.lineTo(x + w - 10, horizonY);
  ctx.stroke();

  // Camera angles & projection params
  const yaw = Math.sin(t * 0.28) * 0.3 + 0.34;
  const pitch = 0.54;
  const cosY = Math.cos(yaw);
  const sinY = Math.sin(yaw);
  const cosP = Math.cos(pitch);
  const sinP = Math.sin(pitch);

  const fov = Math.min(w, h) * 1.42;
  const camDist = 3.15;
  const cx = x + w * 0.5;
  const cy = y + h * 0.58;

  let peakIdx = 0;
  let peakVal = -999;

  for (let r = 0; r < WF_ROWS; r++) {
    const nz = (r / (WF_ROWS - 1)) * 2 - 1; // -1 (back) .. +1 (front)
    for (let c = 0; c < WF_COLS; c++) {
      const nx = (c / (WF_COLS - 1)) * 2 - 1; // -1 (left) .. +1 (right)
      const idx = r * WF_COLS + c;

      // Sample audio wave with row phase offset for traveling 3D terrain wave
      let sample = 0;
      if (wLen > 0) {
        const wIdx = Math.floor(((c / WF_COLS + r * 0.09 + t * 0.14) % 1) * wLen);
        sample = wave[Math.abs(wIdx) % wLen];
      }

      const flankMeter = nx < 0 ? s.meter_l : s.meter_r;
      const radial = Math.exp(-(nx * nx * 0.7 + nz * nz * 0.7));
      const harmonic =
        Math.sin(nx * 3.1 + t * 1.4) * Math.cos(nz * 2.6 - t * 1.1) * (0.14 + energy * 0.24);
      const disp =
        (sample * (0.34 + energy * 0.42) + harmonic + flankMeter * 0.22 * radial) *
        (0.65 + rms * 0.55);

      wfHeight[idx] = disp;
      if (disp > peakVal) {
        peakVal = disp;
        peakIdx = idx;
      }

      // 3D world coords
      const wx = nx * 1.45;
      const wy = -disp * 0.85;
      const wz = nz * 1.15;

      // Rotate Y (yaw) then X (pitch)
      const rx = wx * cosY - wz * sinY;
      const rz1 = wx * sinY + wz * cosY;
      const ry = wy * cosP - rz1 * sinP;
      const rz = wy * sinP + rz1 * cosP + camDist;

      const persp = fov / Math.max(0.6, rz);
      wfProjX[idx] = cx + rx * persp;
      wfProjY[idx] = cy + ry * persp;
    }
  }

  // Draw rows (horizontal ridges) back-to-front
  for (let r = 0; r < WF_ROWS; r++) {
    const depthFrac = r / (WF_ROWS - 1);
    ctx.beginPath();
    for (let c = 0; c < WF_COLS; c++) {
      const idx = r * WF_COLS + c;
      if (c === 0) ctx.moveTo(wfProjX[idx], wfProjY[idx]);
      else ctx.lineTo(wfProjX[idx], wfProjY[idx]);
    }
    ctx.strokeStyle = depthFrac > 0.65 ? p.main : p.dim;
    ctx.globalAlpha = 0.28 + depthFrac * 0.68;
    ctx.lineWidth = depthFrac > 0.7 ? 1.8 : 1.15;
    ctx.stroke();
  }

  // Draw columns (depth ribs)
  ctx.lineWidth = 1;
  for (let c = 0; c < WF_COLS; c++) {
    ctx.beginPath();
    for (let r = 0; r < WF_ROWS; r++) {
      const idx = r * WF_COLS + c;
      if (r === 0) ctx.moveTo(wfProjX[idx], wfProjY[idx]);
      else ctx.lineTo(wfProjX[idx], wfProjY[idx]);
    }
    ctx.strokeStyle = c % 3 === 0 ? p.main : p.dim;
    ctx.globalAlpha = c % 3 === 0 ? 0.42 : 0.22;
    ctx.stroke();
  }
  ctx.globalAlpha = 1;

  // Glowing peak crosshair on highest vertex
  const pkX = wfProjX[peakIdx];
  const pkY = wfProjY[peakIdx];
  ctx.strokeStyle = p.accentA;
  ctx.lineWidth = 1.4;
  ctx.beginPath();
  ctx.moveTo(pkX - 10, pkY);
  ctx.lineTo(pkX + 10, pkY);
  ctx.moveTo(pkX, pkY - 10);
  ctx.lineTo(pkX, pkY + 10);
  ctx.stroke();
  ctx.fillStyle = p.text;
  ctx.beginPath();
  ctx.arc(pkX, pkY, 2.5, 0, Math.PI * 2);
  ctx.fill();

  // Corner technical labels
  ctx.textBaseline = 'top';
  ctx.textAlign = 'left';
  ctx.fillStyle = p.label;
  ctx.font = `13px ${MONO}`;
  ctx.fillText('3D MESH // AUDIO FIELD', x + 14, y + 10);

  ctx.textAlign = 'right';
  ctx.fillStyle = p.accentA;
  ctx.fillText(`PK +${Math.max(0, peakVal).toFixed(2)}`, x + w - 14, y + 10);

  ctx.textBaseline = 'bottom';
  ctx.textAlign = 'left';
  ctx.fillStyle = p.dim;
  ctx.fillText(`E:${Math.round(energy * 100)}%  RMS:${Math.round(rms * 100)}%`, x + 14, y + h - 8);
  ctx.textAlign = 'right';
  ctx.fillText(`LVL ${Math.round(meterAvg * 100)}%`, x + w - 14, y + h - 8);

  ctx.restore();
}

// ── Reusable AI Transmission & Thinking Console Panel ──────────────────────
function drawAiConsole(
  f: Frame,
  x: number,
  y: number,
  w: number,
  h: number,
  compact = false,
) {
  const { ctx, s, t, p, m, w: world } = f;
  ctx.save();
  drawPanelFrame(ctx, p, x, y, w, h, true);

  const pad = 16;
  const active = isModelActive(m.phase);

  // Header
  ctx.textBaseline = 'middle';
  ctx.textAlign = 'left';
  ctx.fillStyle = p.label;
  ctx.font = `700 14px ${MONO}`;
  ctx.fillText('AI DIRECTOR // TRANSMISSION LOG', x + pad, y + 20);

  ctx.textAlign = 'right';
  ctx.fillStyle = active ? p.accentA : p.main;
  ctx.font = `700 13px ${MONO}`;
  ctx.fillText(truncateText(ctx, m.modelName.toUpperCase(), w * 0.42), x + w - pad, y + 20);

  // Divider hairline
  ctx.fillStyle = p.dim;
  ctx.globalAlpha = 0.3;
  ctx.fillRect(x + pad, y + 34, w - pad * 2, 1);
  ctx.globalAlpha = 1;

  if (active) {
    // Crisp animated technical thinking box
    const bx = x + pad;
    const by = y + 44;
    const bw = w - pad * 2;
    const bh = h - 58;

    ctx.fillStyle = 'rgba(20, 14, 8, 0.82)';
    ctx.fillRect(bx, by, bw, bh);
    ctx.strokeStyle = p.accentA;
    ctx.lineWidth = 1.5;
    ctx.strokeRect(bx + 0.5, by + 0.5, bw - 1, bh - 1);

    ctx.textAlign = 'left';
    ctx.fillStyle = p.accentA;
    ctx.font = `700 ${compact ? 15 : 17}px ${MONO}`;
    ctx.fillText(`> ${phaseLabel(m)} // ${m.modelName}`, bx + 12, by + 22);

    // Live elapsed seconds
    const elapsed = formatElapsed(m.startedAtMs) || '0.0s';
    ctx.textAlign = 'right';
    ctx.fillStyle = p.main;
    ctx.font = `700 ${compact ? 20 : 28}px ${DIGITS}`;
    ctx.fillText(elapsed, bx + bw - 12, by + (compact ? 24 : 26));

    // Animated progress waveform bars
    const waveY = by + (compact ? 42 : 52);
    const waveH = compact ? 22 : 34;
    const barCount = 28;
    const barGap = 4;
    const barW = Math.max(4, (bw - 24 - (barCount - 1) * barGap) / barCount);
    const scanIdx = Math.floor((t * 14) % barCount);
    for (let i = 0; i < barCount; i++) {
      const dist = Math.min(Math.abs(i - scanIdx), barCount - Math.abs(i - scanIdx));
      const amp =
        0.2 +
        0.5 * (0.5 + 0.5 * Math.sin(t * 9 + i * 0.55)) +
        (dist < 3 ? (3 - dist) * 0.14 : 0);
      const bh2 = Math.max(4, Math.min(waveH, Math.round(amp * waveH)));
      ctx.fillStyle = dist === 0 ? p.text : dist < 3 ? p.accentA : p.main;
      ctx.globalAlpha = dist < 3 ? 0.95 : 0.45;
      ctx.fillRect(bx + 12 + i * (barW + barGap), waveY + (waveH - bh2) / 2, barW, bh2);
    }
    ctx.globalAlpha = 1;

    // Thinking detail text
    ctx.textAlign = 'left';
    ctx.fillStyle = p.text;
    ctx.font = `${compact ? 15 : 18}px ${MONO}`;
    const detailLines = wrapLines(
      ctx,
      m.detail || 'Synthesizing autonomous radio directive…',
      bw - 24,
      compact ? 2 : 4,
    );
    const lineStartY = waveY + waveH + (compact ? 16 : 24);
    const lineStep = compact ? 20 : 26;
    detailLines.forEach((ln, i) => {
      ctx.fillText(ln, bx + 12, lineStartY + i * lineStep);
    });
  } else {
    // Live wrapped DJ log
    ctx.textAlign = 'left';
    ctx.fillStyle = p.text;
    ctx.font = `${compact ? 18 : 23}px ${UI}`;
    const logLines = wrapLines(ctx, s.dj_log || 'Standby — monitoring dead airwaves.', w - pad * 2, compact ? 3 : 5);
    const lineStep = compact ? 24 : 34;
    const startY = y + (compact ? 56 : 68);
    logLines.forEach((ln, i) => {
      ctx.fillText(ln, x + pad, startY + i * lineStep);
    });

    if (!compact) {
      // Bottom telemetry strip inside console
      const footY = y + h - 54;
      ctx.fillStyle = p.dim;
      ctx.globalAlpha = 0.3;
      ctx.fillRect(x + pad, footY - 14, w - pad * 2, 1);
      ctx.globalAlpha = 1;

      const latStr =
        typeof m.lastLatencyMs === 'number' ? `${(m.lastLatencyMs / 1000).toFixed(1)}s` : '—';
      const cells: Array<[string, string]> = [
        ['BACKEND', m.backend.toUpperCase()],
        ['LATENCY', latStr],
        ['SIGNAL', `${Math.round(s.signal_strength * 100)}%`],
        ['DAY', `D${world.day}`],
      ];
      const cellW = (w - pad * 2) / cells.length;
      cells.forEach(([k, v], i) => {
        const cx = x + pad + i * cellW;
        ctx.fillStyle = p.label;
        ctx.font = `12px ${MONO}`;
        ctx.fillText(k, cx, footY + 2);
        ctx.fillStyle = p.main;
        ctx.font = `700 16px ${MONO}`;
        ctx.fillText(truncateText(ctx, v, cellW - 8), cx, footY + 24);
      });
    }
  }

  ctx.restore();
}

// ── DFT Spectrum Helper ────────────────────────────────────────────────────
const SPEC_BANDS = 48;
const spec = new Float32Array(SPEC_BANDS);
const peaks = new Float32Array(SPEC_BANDS);
function computeSpectrum(wave: number[], gain: number) {
  const N = wave.length;
  if (!N) return { spec, peaks };
  for (let b = 0; b < SPEC_BANDS; b++) {
    const k = Math.max(1, Math.round(Math.pow(N / 2, b / (SPEC_BANDS - 1))));
    let re = 0;
    let im = 0;
    for (let n = 0; n < N; n++) {
      const a = (2 * Math.PI * k * n) / N;
      re += wave[n] * Math.cos(a);
      im -= wave[n] * Math.sin(a);
    }
    const tilt = 1 + b / 10;
    const mag = Math.min(1, (Math.sqrt(re * re + im * im) / (N / 2)) * (1.6 + gain * 2) * tilt);
    spec[b] = Math.max(mag, spec[b] * 0.86);
    peaks[b] = Math.max(spec[b], peaks[b] - 0.012);
  }
  return { spec, peaks };
}

// ── 1. Wireframe Layout (Hero Default) ─────────────────────────────────────
function wireframeLayout(f: Frame) {
  const { ctx, s, t, p } = f;
  clearObsidian(ctx);
  drawTopStatusBar(f);

  const bodyY = 56;
  const bodyH = 378;

  // Left Panel (~620px): 3D Wireframe Visualizer + Vertical L/R VU
  drawMiniWireframe(ctx, s, t, p, 20, bodyY, 544, bodyH);
  drawVerticalVu(ctx, p, 578, bodyY, 58, bodyH, s.meter_l, s.meter_r);

  // Center Panel (~740px): Genre, Station, Oscilloscope, Compact Macros
  const cx = 652;
  const cw = 740;
  drawPanelFrame(ctx, p, cx, bodyY, cw, bodyH, true);

  ctx.textBaseline = 'middle';
  ctx.textAlign = 'left';
  ctx.fillStyle = p.main;
  const gLabel = genreLabel(s.current_genre);
  fitText(ctx, gLabel, cw - 220, 48, DIGITS, '700');
  ctx.fillText(gLabel, cx + 18, bodyY + 38);

  // Frequency tag right-aligned
  ctx.textAlign = 'right';
  ctx.fillStyle = p.text;
  ctx.font = `700 30px ${DIGITS}`;
  ctx.fillText(`${s.frequency_mhz.toFixed(1)}`, cx + cw - 66, bodyY + 38);
  ctx.fillStyle = p.dim;
  ctx.font = `16px ${MONO}`;
  ctx.fillText('MHz', cx + cw - 18, bodyY + 42);

  // Station name + key/bpm/section
  ctx.textAlign = 'left';
  ctx.fillStyle = p.text;
  fitText(ctx, s.station_name, cw - 36, 24, UI, '700');
  ctx.fillText(s.station_name, cx + 18, bodyY + 82);

  ctx.fillStyle = p.label;
  ctx.font = `15px ${MONO}`;
  ctx.fillText(
    `${(s.current_key || 'F minor').toUpperCase()}  ·  ${genreBpm(s)} BPM  ·  ${(s.section_name || 'GROOVE').toUpperCase()}  ·  LOCK ${Math.round(s.signal_strength * 100)}%`,
    cx + 18,
    bodyY + 110,
  );

  // Live multi-trace audio oscilloscope
  drawScopeTraces(ctx, p, s.scope_wave, cx + 18, bodyY + 128, cw - 36, 146);

  // Compact 2×2 macro bars (ENERGY, STATIC, TAPE, SPACE)
  const macros: Array<[string, number, string]> = [
    ['ENERGY', s.energy, p.main],
    ['STATIC', s.radio_static, p.accentA],
    ['TAPE', s.tape_wear, p.accentB],
    ['SPACE', s.space_macro, p.main],
  ];
  const colW = (cw - 54) / 2;
  macros.forEach(([label, val, col], idx) => {
    const mx = cx + 18 + (idx % 2) * (colW + 18);
    const my = bodyY + 298 + Math.floor(idx / 2) * 38;
    ctx.fillStyle = p.label;
    ctx.font = `700 14px ${MONO}`;
    ctx.textAlign = 'left';
    ctx.fillText(label, mx, my);
    ctx.textAlign = 'right';
    ctx.fillStyle = p.text;
    ctx.fillText(`${Math.round(val * 100)}%`, mx + colW, my);
    ctx.textAlign = 'left';
    hbar(ctx, p, mx, my + 12, colW, 10, val, col);
  });

  // Right Panel (~620px): AI DJ Transmission & Thinking Console
  drawAiConsole(f, 1408, bodyY, 620, bodyH, false);
  staticSnow(f);
}

// ── 2. OP-1 Rig Layout (Tape Reels + Ballistic VU + Speaker + Wireframe) ───
interface Op1State {
  reelAngL: number;
  reelAngR: number;
  vuLevel: number;
  lastTime: number;
}
const op1States = new WeakMap<Ctx, Op1State>();

function getOp1State(ctx: Ctx, t: number): Op1State {
  let st = op1States.get(ctx);
  if (!st) {
    st = { reelAngL: 0, reelAngR: 0.7, vuLevel: 0.2, lastTime: t };
    op1States.set(ctx, st);
  }
  return st;
}

function drawTapeReel(
  ctx: Ctx,
  p: Palette,
  cx: number,
  cy: number,
  outerR: number,
  tapeFill: number,
  angle: number,
  flutter: number,
) {
  ctx.save();
  ctx.translate(cx, cy);

  const hubR = outerR * 0.34;
  const packR = hubR + (outerR * 0.92 - hubR) * tapeFill;
  ctx.fillStyle = p.ghost;
  ctx.beginPath();
  ctx.arc(0, 0, packR, 0, Math.PI * 2);
  ctx.fill();

  ctx.strokeStyle = p.dim;
  ctx.lineWidth = 1.5;
  for (let r = hubR + 8; r < packR; r += 9) {
    ctx.beginPath();
    ctx.arc(0, 0, r, 0, Math.PI * 2);
    ctx.stroke();
  }

  ctx.strokeStyle = p.main;
  ctx.lineWidth = 3;
  ctx.beginPath();
  ctx.arc(0, 0, outerR, 0, Math.PI * 2);
  ctx.stroke();

  ctx.rotate(angle + flutter);
  ctx.strokeStyle = p.text;
  ctx.lineWidth = 3.5;
  for (let k = 0; k < 3; k++) {
    const a = (k * Math.PI * 2) / 3;
    ctx.beginPath();
    ctx.moveTo(Math.cos(a) * (hubR * 0.45), Math.sin(a) * (hubR * 0.45));
    ctx.lineTo(Math.cos(a) * (outerR * 0.86), Math.sin(a) * (outerR * 0.86));
    ctx.stroke();

    const ha = a + Math.PI / 3;
    ctx.fillStyle = p.accentB;
    ctx.beginPath();
    ctx.arc(Math.cos(ha) * (outerR * 0.62), Math.sin(ha) * (outerR * 0.62), 5, 0, Math.PI * 2);
    ctx.fill();
  }

  ctx.fillStyle = BG_COLOR;
  ctx.strokeStyle = p.main;
  ctx.lineWidth = 2.5;
  ctx.beginPath();
  ctx.arc(0, 0, hubR * 0.54, 0, Math.PI * 2);
  ctx.fill();
  ctx.stroke();

  ctx.restore();
}

function op1RigLayout(f: Frame) {
  const { ctx, s, t, p } = f;
  clearObsidian(ctx);
  drawTopStatusBar(f);

  const st = getOp1State(ctx, t);
  const dt = Math.max(0, Math.min(0.1, t - st.lastTime));
  st.lastTime = t;

  const bpm = genreBpm(s);
  const speed = (bpm / 120) * (0.65 + s.energy * 1.65);
  const balance = 0.25 + 0.5 * (0.5 + 0.5 * Math.sin(t * 0.08 + s.tape_wear * 2.4));
  const fillL = 0.35 + (1 - balance) * 0.6;
  const fillR = 0.35 + balance * 0.6;
  const flutter = Math.sin(t * 17) * s.tape_wear * 0.08;
  st.reelAngL += (dt * speed * 2.1) / fillL;
  st.reelAngR += (dt * speed * 2.1) / fillR;

  const rawVu = Math.min(1, (s.meter_l + s.meter_r) * 0.58 + waveRms(s.scope_wave) * 0.25);
  st.vuLevel += (rawVu - st.vuLevel) * (rawVu > st.vuLevel ? 0.34 : 0.12);

  const bodyY = 56;
  const bodyH = 378;

  // Module 1: Dual Tape Deck (x: 20..620)
  drawPanelFrame(ctx, p, 20, bodyY, 600, bodyH, true);
  ctx.fillStyle = p.label;
  ctx.font = `700 15px ${MONO}`;
  ctx.textBaseline = 'middle';
  ctx.textAlign = 'left';
  ctx.fillText(`TAPE DECK // WEAR ${Math.round(s.tape_wear * 100)}%`, 36, bodyY + 22);

  const reelY = bodyY + 174;
  const reelLX = 172;
  const reelRX = 468;
  const reelR = 104;

  ctx.strokeStyle = p.accentA;
  ctx.lineWidth = 2.5;
  ctx.beginPath();
  ctx.moveTo(reelLX - reelR * 0.55, reelY + reelR * 0.72);
  ctx.lineTo(136, bodyY + 324);
  ctx.lineTo(504, bodyY + 324);
  ctx.lineTo(reelRX + reelR * 0.55, reelY + reelR * 0.72);
  ctx.stroke();

  for (const gx of [136, 504]) {
    ctx.fillStyle = p.dim;
    ctx.beginPath();
    ctx.arc(gx, bodyY + 324, 9, 0, Math.PI * 2);
    ctx.fill();
  }
  ctx.fillStyle = p.ghost;
  ctx.strokeStyle = p.main;
  ctx.lineWidth = 1.5;
  ctx.fillRect(280, bodyY + 308, 80, 32);
  ctx.strokeRect(280, bodyY + 308, 80, 32);
  ctx.fillStyle = p.text;
  ctx.font = `700 15px ${MONO}`;
  ctx.textAlign = 'center';
  ctx.fillText('HEAD', 320, bodyY + 325);

  drawTapeReel(ctx, p, reelLX, reelY, reelR, fillL, st.reelAngL, flutter);
  drawTapeReel(ctx, p, reelRX, reelY, reelR, fillR, st.reelAngR, -flutter * 0.8);

  // Module 2: Ballistic Analog VU Meter (x: 636..1052)
  const vuX = 636;
  const vuW = 416;
  drawPanelFrame(ctx, p, vuX, bodyY, vuW, bodyH, true);
  ctx.fillStyle = p.label;
  ctx.font = `700 15px ${MONO}`;
  ctx.textAlign = 'left';
  ctx.fillText('ANALOG VU // BALLISTIC', vuX + 16, bodyY + 22);

  const pivX = vuX + vuW / 2;
  const pivY = bodyY + 286;
  const arcR = 164;
  const startA = -Math.PI * 0.78;
  const endA = -Math.PI * 0.22;
  const redStartA = startA + (endA - startA) * 0.76;

  ctx.strokeStyle = p.dim;
  ctx.lineWidth = 5;
  ctx.beginPath();
  ctx.arc(pivX, pivY, arcR, startA, redStartA);
  ctx.stroke();

  ctx.strokeStyle = p.accentA;
  ctx.lineWidth = 6;
  ctx.beginPath();
  ctx.arc(pivX, pivY, arcR, redStartA, endA);
  ctx.stroke();

  const marks = ['-20', '-10', '-5', '-3', '0', '+3'];
  marks.forEach((mk, i) => {
    const frac = i / (marks.length - 1);
    const a = startA + frac * (endA - startA);
    ctx.strokeStyle = frac >= 0.76 ? p.accentA : p.text;
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.moveTo(pivX + Math.cos(a) * (arcR - 12), pivY + Math.sin(a) * (arcR - 12));
    ctx.lineTo(pivX + Math.cos(a) * (arcR + 8), pivY + Math.sin(a) * (arcR + 8));
    ctx.stroke();

    ctx.fillStyle = frac >= 0.76 ? p.accentA : p.label;
    ctx.font = `15px ${MONO}`;
    ctx.textAlign = 'center';
    ctx.fillText(mk, pivX + Math.cos(a) * (arcR + 24), pivY + Math.sin(a) * (arcR + 24));
  });

  const needleA = startA + st.vuLevel * (endA - startA);
  ctx.save();
  ctx.strokeStyle = st.vuLevel > 0.82 ? p.accentA : p.main;
  ctx.shadowColor = st.vuLevel > 0.82 ? p.accentA : p.main;
  ctx.shadowBlur = 10;
  ctx.lineWidth = 3.5;
  ctx.beginPath();
  ctx.moveTo(pivX, pivY);
  ctx.lineTo(pivX + Math.cos(needleA) * (arcR - 4), pivY + Math.sin(needleA) * (arcR - 4));
  ctx.stroke();
  ctx.restore();

  ctx.fillStyle = p.text;
  ctx.beginPath();
  ctx.arc(pivX, pivY, 10, 0, Math.PI * 2);
  ctx.fill();

  ctx.fillStyle = st.vuLevel > 0.82 ? p.accentA : p.ghost;
  ctx.beginPath();
  ctx.arc(vuX + vuW - 24, bodyY + 22, 7, 0, Math.PI * 2);
  ctx.fill();

  ctx.fillStyle = p.label;
  ctx.font = `700 14px ${MONO}`;
  ctx.textAlign = 'left';
  ctx.fillText('L', vuX + 16, bodyY + 332);
  ctx.fillText('R', vuX + 16, bodyY + 356);
  hbar(ctx, p, vuX + 38, bodyY + 325, vuW - 56, 12, s.meter_l, p.main);
  hbar(ctx, p, vuX + 38, bodyY + 349, vuW - 56, 12, s.meter_r, p.accentB);

  // Module 3: Pulsing Acoustic Transducer (x: 1068..1424)
  const spX = 1068;
  const spW = 356;
  drawPanelFrame(ctx, p, spX, bodyY, spW, bodyH, true);
  ctx.fillStyle = p.label;
  ctx.font = `700 15px ${MONO}`;
  ctx.textAlign = 'left';
  ctx.fillText('TRANSDUCER // CONE', spX + 16, bodyY + 22);

  const scx = spX + spW / 2;
  const scy = bodyY + 204;
  const rms = waveRms(s.scope_wave);
  const beatPhase = ((t * bpm) / 60) % 1;
  const pump = 1 + (rms * 0.14 + Math.exp(-beatPhase * 7) * 0.08 * s.energy);

  for (let i = 0; i < 4; i++) {
    const phase = (beatPhase + i * 0.25) % 1;
    const rr = 76 + phase * 72;
    ctx.strokeStyle = i % 2 === 0 ? p.accentB : p.main;
    ctx.globalAlpha = (1 - phase) * (0.24 + rms * 0.72);
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.arc(scx, scy, rr, -0.7, 0.7);
    ctx.stroke();
    ctx.beginPath();
    ctx.arc(scx, scy, rr, Math.PI - 0.7, Math.PI + 0.7);
    ctx.stroke();
  }
  ctx.globalAlpha = 1;

  ctx.strokeStyle = p.dim;
  ctx.lineWidth = 3.5;
  ctx.beginPath();
  ctx.arc(scx, scy, 102, 0, Math.PI * 2);
  ctx.stroke();

  ctx.strokeStyle = p.main;
  ctx.lineWidth = 5;
  ctx.beginPath();
  ctx.arc(scx, scy, 86 * pump, 0, Math.PI * 2);
  ctx.stroke();

  ctx.fillStyle = p.ghost;
  ctx.beginPath();
  ctx.arc(scx, scy, 76 * pump, 0, Math.PI * 2);
  ctx.fill();

  ctx.strokeStyle = p.text;
  ctx.lineWidth = 2.5;
  ctx.beginPath();
  ctx.arc(scx, scy, 30 * (1 + (pump - 1) * 1.4), 0, Math.PI * 2);
  ctx.stroke();

  // Module 4: Compact Corner Wireframe Inset + DJ Log / AI Console (x: 1440..2028)
  drawMiniWireframe(ctx, s, t, p, 1440, bodyY, 588, 206);
  drawAiConsole(f, 1440, bodyY + 218, 588, 160, true);
  staticSnow(f);
}

// ── 3. Spectrum Layout (48-Band DFT + Peak Hold + Wireframe Inset) ─────────
function spectrumLayout(f: Frame) {
  const { ctx, s, c, t, p } = f;
  clearObsidian(ctx);
  drawTopStatusBar(f);

  const bodyY = 56;
  const bodyH = 378;

  // Left Stereo L/R Vertical Meters
  drawPanelFrame(ctx, p, 20, bodyY, 88, bodyH, true);
  drawVerticalVu(ctx, p, 32, bodyY + 12, 64, bodyH - 24, s.meter_l, s.meter_r);

  // Center 48-Band DFT Spectrum Analyzer
  const sx = 124;
  const sw = 1300;
  const sh = 304;
  drawPanelFrame(ctx, p, sx, bodyY, sw, sh, true);

  const { spec: sp, peaks: pk } = computeSpectrum(s.scope_wave, c.gain);
  const padX = 18;
  const top = bodyY + 28;
  const bottom = bodyY + sh - 32;
  const bw = (sw - padX * 2) / SPEC_BANDS;
  const segs = 18;
  const segH = (bottom - top) / segs;

  // Subtle horizontal dB lines
  ctx.strokeStyle = p.ghost;
  ctx.lineWidth = 1;
  for (let g = 1; g < 4; g++) {
    const gy = top + ((bottom - top) * g) / 4;
    ctx.beginPath();
    ctx.moveTo(sx + padX, gy);
    ctx.lineTo(sx + sw - padX, gy);
    ctx.stroke();
  }

  for (let b = 0; b < SPEC_BANDS; b++) {
    const lit = Math.round(sp[b] * segs);
    for (let k = 0; k < segs; k++) {
      ctx.fillStyle =
        k < lit ? (k > segs * 0.8 ? p.accentA : k > segs * 0.6 ? p.accentB : p.main) : p.ghost;
      ctx.fillRect(sx + padX + b * bw + 2, bottom - (k + 1) * segH + 2, bw - 4, segH - 4);
    }
    const pkY = bottom - Math.round(pk[b] * segs) * segH;
    ctx.fillStyle = p.text;
    ctx.fillRect(sx + padX + b * bw + 2, pkY - 2, bw - 4, 3);
  }

  // Frequency axis ticks
  const freqTicks: Array<[number, string]> = [
    [0.02, '60Hz'],
    [0.22, '250Hz'],
    [0.48, '1kHz'],
    [0.74, '4kHz'],
    [0.96, '12kHz'],
  ];
  ctx.fillStyle = p.label;
  ctx.font = `13px ${MONO}`;
  ctx.textBaseline = 'middle';
  ctx.textAlign = 'center';
  for (const [frac, label] of freqTicks) {
    ctx.fillText(label, sx + padX + frac * (sw - padX * 2), bodyY + sh - 14);
  }
  ctx.textAlign = 'left';
  ctx.fillText('48-BAND DFT SPECTRUM // PEAK HOLD', sx + padX, bodyY + 14);

  // Bottom live DJ log footer bar under spectrum
  const fy = bodyY + sh + 12;
  const fh = bodyH - sh - 12;
  drawPanelFrame(ctx, p, sx, fy, sw, fh, false);
  ctx.fillStyle = p.main;
  ctx.font = `700 15px ${MONO}`;
  ctx.fillText(`${s.frequency_mhz.toFixed(1)} MHz · ${s.station_name}`, sx + 16, fy + 20);
  ctx.fillStyle = p.text;
  ctx.font = `17px ${UI}`;
  ctx.fillText(truncateText(ctx, s.dj_log, sw - 32), sx + 16, fy + 44);

  // Right Column: Wireframe Inset + AI Status Console
  drawMiniWireframe(ctx, s, t, p, 1440, bodyY, 588, 214);
  drawAiConsole(f, 1440, bodyY + 226, 588, 152, true);
  staticSnow(f);
}

// ── 4. Topo Scan Layout (Marching Squares + 8×8 Hatched Matrix) ────────────
interface TopoPoi {
  label: string;
  nx: number;
  nz: number;
  elevation: number;
}

interface TopoSegment {
  x1: number;
  z1: number;
  x2: number;
  z2: number;
  levelIdx: number;
}

interface TopoCacheEntry {
  cellMeans: Float32Array;
  contours: TopoSegment[];
  pois: TopoPoi[];
}

const topoCache = new Map<number, TopoCacheEntry>();

function hash2(ix: number, iz: number, seed: number): number {
  let n = Math.imul(ix, 374761393) + Math.imul(iz, 668265263) + Math.imul(seed, 1442695041);
  n = (n ^ (n >>> 13)) >>> 0;
  n = Math.imul(n, 1274126177) >>> 0;
  return ((n ^ (n >>> 16)) >>> 0) / 4294967295;
}

function smoothstep(t: number): number {
  return t * t * (3 - 2 * t);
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
  return a + (b - a) * fx + (c + (d - c) * fx - (a + (b - a) * fx)) * fz;
}

function ridgedFbm(x: number, z: number, seed: number, octaves: number): number {
  let sum = 0;
  let amp = 0.55;
  let freq = 1;
  let norm = 0;
  for (let i = 0; i < octaves; i++) {
    const n = valueNoise2D(x * freq, z * freq, seed + i * 53);
    const sig = 1 - Math.abs(n * 2 - 1);
    sum += sig * sig * amp;
    norm += amp;
    freq *= 2.08;
    amp *= 0.48;
  }
  return sum / norm;
}

function gaussian(dx: number, dz: number, sigma: number): number {
  return Math.exp(-(dx * dx + dz * dz) / (2 * sigma * sigma));
}

function getTopoTerrain(seedBucket: number): TopoCacheEntry {
  const cached = topoCache.get(seedBucket);
  if (cached) return cached;

  const gridSize = 48;
  const heights = new Float32Array(gridSize * gridSize);
  const seed = 1009 + seedBucket * 97;
  const arch = seedBucket % 4;

  let minH = Infinity;
  let maxH = -Infinity;
  for (let j = 0; j < gridSize; j++) {
    const v = j / (gridSize - 1) - 0.5;
    for (let i = 0; i < gridSize; i++) {
      const u = i / (gridSize - 1) - 0.5;
      const ridges = ridgedFbm(u * 4.2, v * 4.2, seed + 101, 4);
      let macro = 0;
      if (arch === 0) {
        macro =
          0.3 +
          0.85 * gaussian(u - 0.08, v + 0.04, 0.2) +
          0.55 * gaussian(u + 0.24, v - 0.14, 0.17) -
          0.5 * gaussian(u + 0.16, v + 0.18, 0.15);
      } else if (arch === 1) {
        const ridgeLine = Math.exp(-Math.pow(u * 0.72 + v * 0.68, 2) / 0.042);
        macro =
          0.26 +
          0.55 * ridgeLine +
          0.65 * gaussian(u + 0.1, v - 0.06, 0.19) -
          0.45 * gaussian(u - 0.22, v - 0.16, 0.14);
      } else if (arch === 2) {
        const r = Math.hypot(u * 1.1, v * 1.1);
        macro =
          0.28 +
          0.74 * Math.exp(-Math.pow(r - 0.26, 2) / 0.02) -
          0.55 * gaussian(u, v, 0.14);
      } else {
        macro =
          0.25 +
          0.82 * gaussian(u + 0.16, v + 0.1, 0.17) +
          0.72 * gaussian(u - 0.2, v - 0.1, 0.18) -
          0.52 * gaussian(u, v + 0.02, 0.13);
      }
      const h = macro * 0.64 + ridges * 0.36;
      heights[j * gridSize + i] = h;
      if (h < minH) minH = h;
      if (h > maxH) maxH = h;
    }
  }

  const span = Math.max(0.0001, maxH - minH);
  let peakI = 0;
  let peakJ = 0;
  let peakVal = -1;
  for (let j = 0; j < gridSize; j++) {
    for (let i = 0; i < gridSize; i++) {
      const idx = j * gridSize + i;
      const nh = Math.pow((heights[idx] - minH) / span, 1.15);
      heights[idx] = nh;
      if (i > 4 && i < gridSize - 5 && j > 4 && j < gridSize - 5 && nh > peakVal) {
        peakVal = nh;
        peakI = i;
        peakJ = j;
      }
    }
  }

  const cellMeans = new Float32Array(64);
  const cellSpan = gridSize / 8;
  for (let cy = 0; cy < 8; cy++) {
    for (let cx = 0; cx < 8; cx++) {
      let sum = 0;
      let count = 0;
      const i0 = Math.floor(cx * cellSpan);
      const i1 = Math.min(gridSize - 1, Math.floor((cx + 1) * cellSpan));
      const j0 = Math.floor(cy * cellSpan);
      const j1 = Math.min(gridSize - 1, Math.floor((cy + 1) * cellSpan));
      for (let j = j0; j <= j1; j++) {
        for (let i = i0; i <= i1; i++) {
          sum += heights[j * gridSize + i];
          count++;
        }
      }
      cellMeans[cy * 8 + cx] = count > 0 ? sum / count : 0;
    }
  }

  const levels = [0.22, 0.34, 0.46, 0.58, 0.7, 0.81, 0.91];
  const contours: TopoSegment[] = [];
  const invN = 1 / (gridSize - 1);
  for (let li = 0; li < levels.length; li++) {
    const level = levels[li];
    for (let j = 0; j < gridSize - 1; j++) {
      for (let i = 0; i < gridSize - 1; i++) {
        const h00 = heights[j * gridSize + i];
        const h10 = heights[j * gridSize + (i + 1)];
        const h11 = heights[(j + 1) * gridSize + (i + 1)];
        const h01 = heights[(j + 1) * gridSize + i];

        let mask = 0;
        if (h00 >= level) mask |= 1;
        if (h10 >= level) mask |= 2;
        if (h11 >= level) mask |= 4;
        if (h01 >= level) mask |= 8;
        if (mask === 0 || mask === 15) continue;

        const x0 = i * invN - 0.5;
        const x1 = (i + 1) * invN - 0.5;
        const z0 = j * invN - 0.5;
        const z1 = (j + 1) * invN - 0.5;
        const interp = (a: number, b: number, va: number, vb: number) => {
          const d = vb - va;
          return Math.abs(d) < 1e-6 ? (a + b) * 0.5 : a + ((level - va) / d) * (b - a);
        };

        const pts: Array<[number, number]> = [];
        if ((mask & 1) !== ((mask >> 1) & 1)) pts.push([interp(x0, x1, h00, h10), z0]);
        if (((mask >> 1) & 1) !== ((mask >> 2) & 1)) pts.push([x1, interp(z0, z1, h10, h11)]);
        if (((mask >> 2) & 1) !== ((mask >> 3) & 1)) pts.push([interp(x1, x0, h11, h01), z1]);
        if (((mask >> 3) & 1) !== (mask & 1)) pts.push([x0, interp(z1, z0, h01, h00)]);

        if (pts.length >= 2) {
          contours.push({ x1: pts[0][0], z1: pts[0][1], x2: pts[1][0], z2: pts[1][1], levelIdx: li });
        }
        if (pts.length === 4) {
          contours.push({ x1: pts[2][0], z1: pts[2][1], x2: pts[3][0], z2: pts[3][1], levelIdx: li });
        }
      }
    }
  }

  const pois: TopoPoi[] = [
    {
      label: 'PEAK',
      nx: peakI * invN - 0.5,
      nz: peakJ * invN - 0.5,
      elevation: Math.round(420 + peakVal * 680),
    },
    { label: 'RLY-A', nx: -0.26, nz: -0.18, elevation: 510 },
    { label: 'RLY-B', nx: 0.25, nz: 0.16, elevation: 625 },
    { label: 'RLY-C', nx: -0.18, nz: 0.24, elevation: 390 },
  ];

  const entry = { cellMeans, contours, pois };
  topoCache.set(seedBucket, entry);
  return entry;
}

function topoScanLayout(f: Frame) {
  const { ctx, s, t, p } = f;
  clearObsidian(ctx);
  drawTopStatusBar(f);

  const bodyY = 56;
  const bodyH = 378;
  const seedBucket = Math.max(0, Math.round((s.frequency_mhz - FM_MIN) * 1.4));
  const terrain = getTopoTerrain(seedBucket);
  const rms = waveRms(s.scope_wave);
  const pulse = 1 + (s.energy * 0.08 + rms * 0.12) * Math.sin(t * 3.2);

  // Left: Topographic Iso-Contour Map
  const mx = 20;
  const mw = 1024;
  drawPanelFrame(ctx, p, mx, bodyY, mw, bodyH, true);

  ctx.strokeStyle = p.ghost;
  ctx.lineWidth = 1;
  for (let gx = 1; gx < 8; gx++) {
    const x = mx + (mw * gx) / 8;
    ctx.beginPath();
    ctx.moveTo(x, bodyY);
    ctx.lineTo(x, bodyY + bodyH);
    ctx.stroke();
  }
  for (let gy = 1; gy < 4; gy++) {
    const y = bodyY + (bodyH * gy) / 4;
    ctx.beginPath();
    ctx.moveTo(mx, y);
    ctx.lineTo(mx + mw, y);
    ctx.stroke();
  }

  ctx.save();
  ctx.beginPath();
  ctx.rect(mx + 2, bodyY + 2, mw - 4, bodyH - 4);
  ctx.clip();

  const cx = mx + mw / 2;
  const cy = bodyY + bodyH / 2;
  const sx = mw * 0.96 * pulse;
  const sy = bodyH * 0.94 * pulse;

  for (let li = 0; li < 7; li++) {
    ctx.beginPath();
    for (let k = 0; k < terrain.contours.length; k++) {
      const seg = terrain.contours[k];
      if (seg.levelIdx !== li) continue;
      ctx.moveTo(cx + seg.x1 * sx, cy + seg.z1 * sy);
      ctx.lineTo(cx + seg.x2 * sx, cy + seg.z2 * sy);
    }
    ctx.strokeStyle = li >= 5 ? p.accentA : li >= 3 ? p.main : li >= 1 ? p.dim : p.ghost;
    ctx.lineWidth = li >= 5 ? 2.2 : li >= 3 ? 1.6 : 1.1;
    ctx.stroke();
  }

  // Radar scan sweep
  const scanX = mx + ((t * 140) % mw);
  const grad = ctx.createLinearGradient(scanX - 84, 0, scanX, 0);
  grad.addColorStop(0, 'rgba(0,0,0,0)');
  grad.addColorStop(1, p.main);
  ctx.globalAlpha = 0.2 + rms * 0.24;
  ctx.fillStyle = grad;
  ctx.fillRect(scanX - 84, bodyY, 84, bodyH);
  ctx.globalAlpha = 0.85;
  ctx.strokeStyle = p.main;
  ctx.lineWidth = 2;
  ctx.beginPath();
  ctx.moveTo(scanX, bodyY);
  ctx.lineTo(scanX, bodyY + bodyH);
  ctx.stroke();
  ctx.globalAlpha = 1;

  // Peak & Relay callouts
  ctx.textBaseline = 'middle';
  ctx.textAlign = 'left';
  for (const poi of terrain.pois) {
    const px = cx + poi.nx * sx;
    const py = cy + poi.nz * sy;
    const isPeak = poi.label === 'PEAK';
    ctx.strokeStyle = isPeak ? p.accentA : p.text;
    ctx.lineWidth = 1.8;
    ctx.beginPath();
    ctx.arc(px, py, isPeak ? 9 : 5, 0, Math.PI * 2);
    ctx.stroke();
    ctx.beginPath();
    ctx.moveTo(px - 13, py);
    ctx.lineTo(px + 13, py);
    ctx.moveTo(px, py - 13);
    ctx.lineTo(px, py + 13);
    ctx.stroke();

    ctx.fillStyle = isPeak ? p.accentA : p.text;
    ctx.font = `${isPeak ? '700 17' : '15'}px ${MONO}`;
    const elev = Math.round(poi.elevation * (0.95 + s.energy * 0.12));
    ctx.fillText(`${poi.label} +${elev}m`, px + 14, py - 6);
  }
  ctx.restore();

  ctx.fillStyle = '#07090c';
  ctx.fillRect(mx + 10, bodyY + 8, 344, 24);
  ctx.fillStyle = p.main;
  ctx.font = `700 14px ${MONO}`;
  ctx.textBaseline = 'middle';
  ctx.textAlign = 'left';
  ctx.fillText(`TOPO SCAN // SECTOR ${s.frequency_mhz.toFixed(1)} MHz`, mx + 16, bodyY + 20);

  // Center: 8×8 Hatched Scan Matrix
  const dx = 1060;
  const dw = 364;
  drawPanelFrame(ctx, p, dx, bodyY, dw, bodyH, true);
  ctx.fillStyle = p.label;
  ctx.font = `700 14px ${MONO}`;
  ctx.fillText('DAT 8×8 SCAN MATRIX', dx + 16, bodyY + 20);

  const gridPad = 18;
  const gridTop = bodyY + 38;
  const cellSize = (dw - gridPad * 2) / 8;
  const scanThreshold = 0.62 - s.energy * 0.28 - rms * 0.12;
  const wave = s.scope_wave;

  for (let cyIdx = 0; cyIdx < 8; cyIdx++) {
    for (let cxIdx = 0; cxIdx < 8; cxIdx++) {
      const idx = cyIdx * 8 + cxIdx;
      const waveIdx = wave.length ? Math.floor((idx / 64) * wave.length) : 0;
      const liveMod = wave.length ? Math.abs(wave[waveIdx]) * 0.25 : 0;
      const val = Math.min(1, terrain.cellMeans[idx] + liveMod);
      const rx = dx + gridPad + cxIdx * cellSize + 2;
      const ry = gridTop + cyIdx * cellSize + 2;
      const rw = cellSize - 4;
      const rh = cellSize - 4;

      if (val >= scanThreshold + 0.22) {
        ctx.fillStyle = p.accentA;
        ctx.globalAlpha = 0.35 + val * 0.45;
        ctx.fillRect(rx, ry, rw, rh);
        ctx.globalAlpha = 1;
        ctx.strokeStyle = p.accentA;
        ctx.lineWidth = 1.4;
        ctx.strokeRect(rx, ry, rw, rh);
      } else if (val >= scanThreshold) {
        ctx.strokeStyle = p.main;
        ctx.lineWidth = 1.3;
        ctx.strokeRect(rx, ry, rw, rh);
        ctx.beginPath();
        ctx.moveTo(rx, ry + rh);
        ctx.lineTo(rx + rw, ry);
        ctx.moveTo(rx, ry + rh * 0.5);
        ctx.lineTo(rx + rw * 0.5, ry);
        ctx.moveTo(rx + rw * 0.5, ry + rh);
        ctx.lineTo(rx + rw, ry + rh * 0.5);
        ctx.stroke();
      } else {
        ctx.fillStyle = p.ghost;
        ctx.fillRect(rx, ry, rw, rh);
      }
    }
  }

  // Right Panel: AI Console + DJ Log
  drawAiConsole(f, 1440, bodyY, 588, bodyH, false);
  staticSnow(f);
}

// ── 5. Phosphor Layout (XY Lissajous with Persistence + Telemetry) ─────────
function phosphorLayout(f: Frame) {
  const { ctx, s, c, p } = f;
  const bodyY = 56;
  const bodyH = 378;
  const xyX = 20;
  const xyW = 1380;

  // Solidly clear borders, top bar, and right panel so text never smears
  ctx.globalAlpha = 1;
  ctx.fillStyle = BG_COLOR;
  ctx.fillRect(0, 0, SCREEN_W, bodyY);
  ctx.fillRect(0, bodyY, xyX, SCREEN_H - bodyY);
  ctx.fillRect(0, bodyY + bodyH, SCREEN_W, SCREEN_H - (bodyY + bodyH));
  ctx.fillRect(xyX + xyW, bodyY, SCREEN_W - (xyX + xyW), SCREEN_H - bodyY);

  drawTopStatusBar(f);

  // Phosphor persistence fade inside the XY oscilloscope region only
  ctx.save();
  ctx.beginPath();
  ctx.rect(xyX, bodyY, xyW, bodyH);
  ctx.clip();

  ctx.fillStyle = 'rgba(5, 6, 7, 0.22)';
  ctx.fillRect(xyX, bodyY, xyW, bodyH);

  const cx = xyX + xyW / 2;
  const cy = bodyY + bodyH / 2;
  const R = bodyH * 0.43;

  // Fine graticule
  ctx.strokeStyle = p.ghost;
  ctx.lineWidth = 1;
  for (let i = -5; i <= 5; i++) {
    ctx.beginPath();
    ctx.moveTo(cx + i * R * 0.65, bodyY + 12);
    ctx.lineTo(cx + i * R * 0.65, bodyY + bodyH - 12);
    ctx.stroke();
  }
  for (let i = -2; i <= 2; i++) {
    ctx.beginPath();
    ctx.moveTo(xyX + 12, cy + i * R * 0.5);
    ctx.lineTo(xyX + xyW - 12, cy + i * R * 0.5);
    ctx.stroke();
  }

  // Glowing XY Lissajous beam
  const wave = s.scope_wave;
  if (wave.length) {
    const q = Math.floor(wave.length / 4);
    ctx.strokeStyle = p.main;
    ctx.lineWidth = 2.8;
    ctx.shadowColor = p.main;
    ctx.shadowBlur = 14;
    ctx.beginPath();
    for (let i = 0; i < wave.length; i++) {
      const px = cx + wave[i] * R * 2.6 * (0.6 + c.balance * 0.8);
      const py = cy - wave[(i + q) % wave.length] * R;
      if (i === 0) ctx.moveTo(px, py);
      else ctx.lineTo(px, py);
    }
    ctx.stroke();
    ctx.shadowBlur = 0;
  }

  // Scope corner label
  ctx.fillStyle = '#07090c';
  ctx.fillRect(xyX + 10, bodyY + 8, 324, 24);
  ctx.fillStyle = p.label;
  ctx.font = `700 14px ${MONO}`;
  ctx.textBaseline = 'middle';
  ctx.textAlign = 'left';
  ctx.fillText(
    `XY PHOSPHOR // GAIN ×${(0.4 + c.gain * 1.2).toFixed(1)}`,
    xyX + 16,
    bodyY + 20,
  );
  ctx.restore();

  // Crisp outer frame around XY scope
  ctx.strokeStyle = p.dim;
  ctx.globalAlpha = 0.45;
  ctx.lineWidth = 1;
  ctx.strokeRect(xyX + 0.5, bodyY + 0.5, xyW - 1, bodyH - 1);
  ctx.globalAlpha = 1;

  // Right Panel: Live Waveform + Telemetry + AI Console
  const rx = 1416;
  const rw = 612;
  drawPanelFrame(ctx, p, rx, bodyY, rw, 198, true);
  ctx.fillStyle = p.label;
  ctx.font = `700 14px ${MONO}`;
  ctx.textBaseline = 'middle';
  ctx.textAlign = 'left';
  ctx.fillText('TIME-DOMAIN // TELEMETRY', rx + 16, bodyY + 20);
  ctx.textAlign = 'right';
  ctx.fillStyle = p.main;
  ctx.fillText(`${s.frequency_mhz.toFixed(1)} MHz`, rx + rw - 16, bodyY + 20);

  drawScopeTraces(ctx, p, s.scope_wave, rx + 16, bodyY + 36, rw - 32, 98);

  const stats: Array<[string, number, string]> = [
    ['ENERGY', s.energy, p.main],
    ['STATIC', s.radio_static, p.accentA],
    ['TAPE', s.tape_wear, p.accentB],
  ];
  const sw2 = (rw - 56) / 3;
  stats.forEach(([lbl, v, col], i) => {
    const bx = rx + 16 + i * (sw2 + 12);
    ctx.textAlign = 'left';
    ctx.fillStyle = p.label;
    ctx.font = `13px ${MONO}`;
    ctx.fillText(lbl, bx, bodyY + 154);
    ctx.textAlign = 'right';
    ctx.fillStyle = p.text;
    ctx.fillText(`${Math.round(v * 100)}%`, bx + sw2, bodyY + 154);
    hbar(ctx, p, bx, bodyY + 166, sw2, 10, v, col);
  });

  drawAiConsole(f, rx, bodyY + 210, rw, 168, true);
}

// ── Layout Registry & Main Draw Entry ──────────────────────────────────────
type LayoutFn = (f: Frame) => void;

const isMinimal = (name: LayoutName): name is keyof typeof MINIMAL_LAYOUTS => name in MINIMAL_LAYOUTS;
const minimalStrip =
  (name: keyof typeof MINIMAL_LAYOUTS): LayoutFn =>
  (f) =>
    MINIMAL_LAYOUTS[name]({ ctx: f.ctx, s: f.s, c: f.c, t: f.t, accent: f.p.accentA, w: SCREEN_W, h: SCREEN_H });

export const LAYOUTS: Record<LayoutName, LayoutFn> = {
  'Mono Deck': minimalStrip('Mono Deck'),
  'Mono Wave': minimalStrip('Mono Wave'),
  'Mono Scope': minimalStrip('Mono Scope'),
  'Mono Spectrum': minimalStrip('Mono Spectrum'),
  'Mono Dial': minimalStrip('Mono Dial'),
  'Mono Rings': minimalStrip('Mono Rings'),
  'Mono Type': minimalStrip('Mono Type'),
  Wireframe: wireframeLayout,
  'OP-1 Rig': op1RigLayout,
  Spectrum: spectrumLayout,
  'Topo Scan': topoScanLayout,
  Phosphor: phosphorLayout,
};

const lastLayout = new WeakMap<Ctx, LayoutName>();

export function drawScreen(
  ctx: Ctx,
  s: RadioSnapshot,
  c: RadioControls,
  time: number,
  layout: LayoutName = 'Wireframe',
  palette: Palette = PALETTES['NF-01 Amber'],
  world: WorldState = DEFAULT_WORLD,
  modelActivity: ModelActivity = radio.modelActivity,
) {
  if (lastLayout.get(ctx) !== layout) {
    lastLayout.set(ctx, layout);
    clearObsidian(ctx, false);
  }
  const fn = LAYOUTS[layout] ?? LAYOUTS.Wireframe;
  fn({ ctx, s, c, t: time, p: palette, w: world, m: modelActivity });
}

// ── 3:2 Screen Composition (NF-01 180 × 120 mm display) ────────────────────
/**
 * The NF-01's 3:2 screen (180 × 120 mm, ~11.4 px/mm). The five strip layouts are
 * rendered offscreen at 2× and re-composed: the status bar across the top, the
 * main visual area across the full width, the AI console column below-left, and
 * a broadcast panel (station, DJ log, scope, macros, world) below-right.
 * The 2048 × 448 strip itself (Android faceplate) is unchanged.
 */
export const SCREEN32_W = 2048;
export const SCREEN32_H = 1365;

const STRIP_SCALE = 2;
/** Where each strip layout's main visuals end and its AI console / inset column begins. */
const SPLIT: Partial<Record<LayoutName, { mainW: number; sideX: number }>> = {
  Wireframe: { mainW: 1400, sideX: 1400 },
  'OP-1 Rig': { mainW: 1432, sideX: 1432 },
  Spectrum: { mainW: 1432, sideX: 1432 },
  'Topo Scan': { mainW: 1432, sideX: 1432 },
  Phosphor: { mainW: 1408, sideX: 1408 },
};
let stripCanvas: { ctx: Ctx } | null = null;

function getStrip(): Ctx | null {
  if (stripCanvas) return stripCanvas.ctx;
  if (typeof document === 'undefined') return null;
  const cv = document.createElement('canvas');
  cv.width = SCREEN_W * STRIP_SCALE;
  cv.height = SCREEN_H * STRIP_SCALE;
  const ctx = cv.getContext('2d');
  if (!ctx) return null;
  stripCanvas = { ctx };
  return ctx;
}

function drawBroadcastPanel(f: Frame, x: number, y: number, w: number, h: number) {
  const { ctx, s, c, t, p, w: world } = f;
  drawPanelFrame(ctx, p, x, y, w, h, true);
  const pad = 26;
  const ix = x + pad;
  const iw = w - pad * 2;
  ctx.textBaseline = 'middle';
  ctx.textAlign = 'left';
  ctx.fillStyle = p.label;
  ctx.font = `700 19px ${MONO}`;
  ctx.fillText('SPECTRUM // 48-BAND · PEAK', ix, y + pad + 6);
  ctx.textAlign = 'right';
  ctx.fillStyle = p.main;
  ctx.fillText(`${genreBpm(s)} BPM`, ix + iw, y + pad + 6);
  ctx.textAlign = 'left';

  // 48-band spectrum with peak hold
  const { spec: sp, peaks: pk } = computeSpectrum(s.scope_wave, c.gain);
  const top = y + pad + 30;
  const specH = Math.max(120, h * 0.44);
  const bottom = top + specH;
  const bw = iw / SPEC_BANDS;
  for (let b = 0; b < SPEC_BANDS; b++) {
    const bx = ix + b * bw + 1;
    const v = Math.min(1, sp[b]);
    const segs = 22;
    const lit = Math.round(v * segs);
    const segH = specH / segs;
    for (let k = 0; k < segs; k++) {
      ctx.fillStyle = k < lit ? (k > segs * 0.82 ? p.accentA : k > segs * 0.6 ? p.text : p.main) : p.ghost;
      ctx.fillRect(bx, bottom - (k + 1) * segH + 1, bw - 3, segH - 2);
    }
    const py = bottom - Math.min(1, pk[b]) * specH;
    ctx.fillStyle = p.text;
    ctx.fillRect(bx, py - 2, bw - 3, 3);
  }

  // macros the strip layouts don't show (2 × 3)
  const macros: Array<[string, number, string]> = [
    ['ENERGY', s.energy, p.main],
    ['STATIC', s.radio_static, p.accentA],
    ['RAIN', s.ambience, p.accentB],
    ['REVERB', s.reverb_mix ?? s.space_macro, p.main],
    ['DELAY', s.delay_mix ?? 0.3, p.accentB],
    ['TAPE', s.tape_wear, p.accentA],
  ];
  const colW = (iw - 28) / 2;
  const mTop = bottom + 34;
  const rowH = Math.min(52, (y + h - pad - 40 - mTop) / 3);
  macros.forEach(([label, val, col], i) => {
    const mx = ix + (i % 2) * (colW + 28);
    const my = mTop + Math.floor(i / 2) * rowH;
    ctx.fillStyle = p.label;
    ctx.font = `700 18px ${MONO}`;
    ctx.textAlign = 'left';
    ctx.fillText(label, mx, my);
    ctx.textAlign = 'right';
    ctx.fillStyle = p.text;
    ctx.fillText(`${Math.round(val * 100)}%`, mx + colW, my);
    ctx.textAlign = 'left';
    hbar(ctx, p, mx, my + 13, colW, 11, val, col);
  });

  // world strip
  ctx.fillStyle = p.label;
  ctx.font = `19px ${MONO}`;
  const blink = Math.sin(t * 2) > 0 ? '●' : '○';
  ctx.fillText(
    truncateText(
      ctx,
      `${blink} DAY ${world.day} · ${formatTimeOfDay(world.time_of_day)} · ${formatWeatherShort(world.weather)} · KP ${world.solar_kp} · BAT ${world.battery_pct}%`,
      iw,
    ),
    ix,
    y + h - pad,
  );
}

/**
 * Draw the active layout onto the NF-01's 3:2 screen canvas (`SCREEN32_W × SCREEN32_H`).
 * Same arguments as `drawScreen`.
 */
export function drawScreen32(
  ctx: Ctx,
  s: RadioSnapshot,
  c: RadioControls,
  time: number,
  layout: LayoutName = 'Wireframe',
  palette: Palette = PALETTES['NF-01 Amber'],
  world: WorldState = DEFAULT_WORLD,
  modelActivity: ModelActivity = radio.modelActivity,
) {
  if (isMinimal(layout)) {
    // the minimal visualizers are size-agnostic: draw them natively at 3:2
    ctx.save();
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    MINIMAL_LAYOUTS[layout]({ ctx, s, c, t: time, accent: palette.accentA, w: SCREEN32_W, h: SCREEN32_H });
    ctx.restore();
    return;
  }
  const strip = getStrip();
  if (!strip) return;
  strip.setTransform(STRIP_SCALE, 0, 0, STRIP_SCALE, 0, 0);
  drawScreen(strip, s, c, time, layout, palette, world, modelActivity);
  strip.setTransform(1, 0, 0, 1, 0, 0);
  const src = strip.canvas;
  const k = STRIP_SCALE;

  ctx.save();
  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.globalAlpha = 1;
  ctx.fillStyle = BG_COLOR;
  ctx.fillRect(0, 0, SCREEN32_W, SCREEN32_H);
  ctx.imageSmoothingEnabled = true;
  ctx.imageSmoothingQuality = 'high';

  // status bar, 1:1 across the top
  ctx.drawImage(src, 0, 0, SCREEN_W * k, TOP_BAR_H * k, 0, 0, SCREEN32_W, TOP_BAR_H);

  // main visual area scaled to the full width
  const bodySrcY = TOP_BAR_H;
  const bodySrcH = SCREEN_H - TOP_BAR_H;
  const split = SPLIT[layout] ?? SPLIT.Wireframe!;
  const mainScale = SCREEN32_W / split.mainW;
  const mainH = bodySrcH * mainScale;
  const rowY = TOP_BAR_H + 8;
  ctx.drawImage(src, 0, bodySrcY * k, split.mainW * k, bodySrcH * k, 0, rowY, SCREEN32_W, mainH);

  // AI console / inset column below-left
  const row2Y = rowY + mainH + 6;
  const row2H = SCREEN32_H - row2Y - 12;
  const sideW = SCREEN_W - split.sideX;
  const sideScale = row2H / bodySrcH;
  const sideDW = sideW * sideScale;
  ctx.drawImage(src, split.sideX * k, bodySrcY * k, sideW * k, bodySrcH * k, 0, row2Y, sideDW, row2H);

  // broadcast panel below-right
  const f: Frame = { ctx, s, c, t: time, p: palette, w: world, m: modelActivity };
  const bx = sideDW + 14;
  drawBroadcastPanel(f, bx, row2Y + 12, SCREEN32_W - bx - 20, row2H - 22);
  ctx.restore();
}
