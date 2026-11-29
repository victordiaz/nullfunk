import { FM_MAX, FM_MIN, GENRE_BPM, GENRE_BY_SLUG, LIVE_GENRES } from './genres';
import type { RadioControls, RadioSnapshot } from './types';

/**
 * Minimal monochrome visualizers: off-white ink on black with exactly one accent
 * colour (the active palette's `main`). Size-agnostic: they lay themselves out from
 * the canvas size, so they work on the NF-01's 3:2 screen and on the 2048 × 448 strip.
 */

type Ctx = CanvasRenderingContext2D;

export interface MinimalFrame {
  ctx: Ctx;
  s: RadioSnapshot;
  c: RadioControls;
  t: number;
  /** the single accent colour */
  accent: string;
  w: number;
  h: number;
}

const BG = '#050607';
const INK = '242, 239, 233';
const ink = (a: number) => `rgba(${INK}, ${a})`;
const MONO = "'IBM Plex Mono', 'SF Mono', ui-monospace, Menlo, monospace";
const LIGHT = "'IBM Plex Sans', 'Helvetica Neue', system-ui, sans-serif";

// ── shared bits ─────────────────────────────────────────────────────────────
function clear(f: MinimalFrame) {
  f.ctx.globalAlpha = 1;
  f.ctx.fillStyle = BG;
  f.ctx.fillRect(0, 0, f.w, f.h);
}

const unit = (f: MinimalFrame) => Math.min(f.w, f.h * 1.5) / 100; // 1% of a 3:2 box
const margin = (f: MinimalFrame) => unit(f) * 5;

function genre(s: RadioSnapshot) {
  return (GENRE_BY_SLUG[s.current_genre]?.displayName ?? s.current_genre.replace(/-/g, ' ')).toUpperCase();
}
function bpm(s: RadioSnapshot) {
  return Math.round(s.bpm ?? GENRE_BPM[s.current_genre] ?? 124);
}
/** 0..1 phase within the current beat (for the single accent pulse). */
function beatPhase(f: MinimalFrame) {
  return ((f.t * bpm(f.s)) / 60) % 1;
}

/** Top: only the frequency, small, top-right (almost no text). */
function header(f: MinimalFrame, showFreq = true) {
  if (!showFreq) return;
  const { ctx, s } = f;
  const u = unit(f);
  const m = margin(f);
  ctx.textBaseline = 'alphabetic';
  ctx.font = `${Math.round(u * 1.8)}px ${MONO}`;
  ctx.fillStyle = ink(0.75);
  ctx.textAlign = 'right';
  ctx.fillText(s.frequency_mhz.toFixed(1), f.w - m, m + u * 1.4);
  ctx.textAlign = 'left';
}

/** Bottom: a hairline that fills over the 8-bar phrase, the newest beat as the accent. No text. */
function footer(f: MinimalFrame) {
  const { ctx, s } = f;
  const u = unit(f);
  const m = margin(f);
  const y = f.h - m;
  const span = f.w - 2 * m;
  const beats = (f.t * bpm(s)) / 60;
  const phrase = (beats % 32) / 32;
  ctx.fillStyle = ink(0.12);
  ctx.fillRect(m, y, span, Math.max(1, u * 0.15));
  ctx.fillStyle = ink(0.6);
  ctx.fillRect(m, y, span * phrase, Math.max(1, u * 0.15));
  ctx.fillStyle = f.accent;
  ctx.fillRect(m + span * phrase - u * 0.3, y - u * 0.5, u * 0.6, u * 1.15);
}

/** RMS level of the scope (0..1). */
function level(wave: number[]) {
  if (!wave.length) return 0;
  let sum = 0;
  for (const v of wave) sum += v * v;
  return Math.min(1, Math.sqrt(sum / wave.length) * 2);
}

// small DFT → smoothed spectrum with peak hold
const BANDS = 64;
const spec = new Float32Array(BANDS);
const peaks = new Float32Array(BANDS);
function spectrum(wave: number[]) {
  const N = wave.length || 1;
  for (let b = 0; b < BANDS; b++) {
    // log-spaced bins from 2 up to N/2 (skip DC / the lowest bin, which only carries the kick envelope)
    const k = Math.max(2, Math.round(2 * Math.pow(N / 4, b / (BANDS - 1))));
    let re = 0;
    let im = 0;
    for (let n = 0; n < N; n++) {
      const a = (2 * Math.PI * k * n) / N;
      re += wave[n] * Math.cos(a);
      im -= wave[n] * Math.sin(a);
    }
    const mag = Math.min(1, (Math.sqrt(re * re + im * im) / (N / 2)) * 1.7 * (1 + b / 16));
    spec[b] = Math.max(mag, spec[b] * 0.86);
    peaks[b] = Math.max(spec[b], peaks[b] - 0.01);
  }
}

// ── 1. Mono Wave: a rolling mirrored waveform; the newest bar is the accent ──
const WAVE_COLS = 120;
const waveHistory = new Float32Array(WAVE_COLS);
let waveLast = -1;
function monoWave(f: MinimalFrame) {
  const { ctx, s, t } = f;
  clear(f);
  header(f);
  footer(f);
  const u = unit(f);
  const m = margin(f);
  // advance the history ~24 times a second
  if (t - waveLast > 1 / 24 || t < waveLast) {
    waveLast = t;
    waveHistory.copyWithin(0, 1);
    waveHistory[WAVE_COLS - 1] = Math.min(1, level(s.scope_wave) * (0.3 + s.energy * 0.35) * (0.7 + Math.random() * 0.3));
  }
  const top = m + u * 6;
  const bottom = f.h - m - u * 5;
  const cy = (top + bottom) / 2;
  const half = (bottom - top) / 2;
  const step = (f.w - 2 * m) / WAVE_COLS;
  const bw = Math.max(1.5, step * 0.38);
  for (let i = 0; i < WAVE_COLS; i++) {
    const v = waveHistory[i];
    const hgt = Math.max(u * 0.25, v * half);
    const x = m + i * step + (step - bw) / 2;
    const newest = i === WAVE_COLS - 1;
    ctx.fillStyle = newest ? f.accent : ink(0.25 + 0.65 * (i / WAVE_COLS));
    ctx.fillRect(x, cy - hgt, bw, hgt * 2);
  }
  ctx.fillStyle = ink(0.18);
  ctx.fillRect(m, cy - 0.5, f.w - 2 * m, 1);
}

// ── 2. Mono Scope: one hairline trace; the trigger mark is the accent ────────
let scopeGhost: Float32Array | null = null;
function monoScope(f: MinimalFrame) {
  const { ctx, s } = f;
  clear(f);
  header(f, false);
  footer(f);
  const u = unit(f);
  const m = margin(f);
  const wave = s.scope_wave;
  const top = m + u * 8;
  const bottom = f.h - m - u * 16;
  const cy = (top + bottom) / 2;
  const amp = (bottom - top) / 2;
  if (!scopeGhost || scopeGhost.length !== wave.length) scopeGhost = new Float32Array(wave.length);
  // graticule: a few faint ticks only
  ctx.fillStyle = ink(0.12);
  for (let i = 0; i <= 10; i++) ctx.fillRect(m + ((f.w - 2 * m) * i) / 10, cy - u * 0.6, 1, u * 1.2);
  ctx.fillRect(m, cy, f.w - 2 * m, 1);
  const trace = (vals: ArrayLike<number>, color: string, width: number) => {
    ctx.strokeStyle = color;
    ctx.lineWidth = width;
    ctx.lineJoin = 'round';
    ctx.beginPath();
    for (let i = 0; i < vals.length; i++) {
      const x = m + (i / Math.max(1, vals.length - 1)) * (f.w - 2 * m);
      const y = cy - vals[i] * amp * 0.9;
      if (i === 0) ctx.moveTo(x, y);
      else ctx.lineTo(x, y);
    }
    ctx.stroke();
  };
  trace(scopeGhost, ink(0.18), Math.max(1, u * 0.18));
  trace(wave, ink(0.92), Math.max(1.5, u * 0.28));
  for (let i = 0; i < wave.length; i++) scopeGhost[i] = scopeGhost[i] * 0.6 + wave[i] * 0.4;
  // trigger mark (accent) on the left edge at the first sample
  const y0 = cy - (wave[0] ?? 0) * amp * 0.9;
  ctx.fillStyle = f.accent;
  ctx.beginPath();
  ctx.moveTo(m - u * 1.6, y0 - u * 0.8);
  ctx.lineTo(m - u * 0.4, y0);
  ctx.lineTo(m - u * 1.6, y0 + u * 0.8);
  ctx.fill();
  // big light frequency, bottom left
  ctx.fillStyle = ink(0.95);
  ctx.font = `300 ${Math.round(u * 7)}px ${LIGHT}`;
  ctx.textBaseline = 'alphabetic';
  ctx.fillText(s.frequency_mhz.toFixed(1), m - u * 0.4, f.h - m - u * 4);
}

// ── 3. Mono Spectrum: hairline bands; peak-hold ticks are the accent ─────────
function monoSpectrum(f: MinimalFrame) {
  const { ctx, s } = f;
  clear(f);
  header(f);
  footer(f);
  spectrum(s.scope_wave);
  const u = unit(f);
  const m = margin(f);
  const top = m + u * 7;
  const bottom = f.h - m - u * 6;
  const span = f.w - 2 * m;
  const step = span / BANDS;
  const lw = Math.max(1.5, step * 0.22);
  for (let b = 0; b < BANDS; b++) {
    const x = m + b * step + step / 2;
    const v = spec[b];
    ctx.fillStyle = ink(0.85);
    ctx.fillRect(x - lw / 2, bottom - v * (bottom - top), lw, v * (bottom - top));
    const py = bottom - peaks[b] * (bottom - top);
    ctx.fillStyle = f.accent;
    ctx.fillRect(x - step * 0.3, py - u * 0.35, step * 0.6, Math.max(1.5, u * 0.3));
  }
  ctx.fillStyle = ink(0.2);
  ctx.fillRect(m, bottom, span, 1);
  ctx.font = `${Math.round(u * 1.5)}px ${MONO}`;
  ctx.fillStyle = ink(0.35);
  ['20', '200', '2k', '20k'].forEach((l, i) => ctx.fillText(l, m + (span * i) / 3 - (i === 3 ? u * 3 : 0), bottom + u * 2.6));
}

// ── 4. Mono Dial: an FM scale with every station; the needle is the accent ───
function monoDial(f: MinimalFrame) {
  const { ctx, s, t } = f;
  clear(f);
  header(f, false);
  footer(f);
  const u = unit(f);
  const m = margin(f);
  const span = f.w - 2 * m;
  const xOf = (mhz: number) => m + ((mhz - FM_MIN) / (FM_MAX - FM_MIN)) * span;
  const base = f.h * 0.42;
  // minor / major ticks
  for (let k = Math.ceil(FM_MIN * 2) / 2; k <= FM_MAX + 1e-6; k += 0.5) {
    const major = Math.abs(k - Math.round(k)) < 1e-6 && Math.round(k) % 2 === 0;
    ctx.fillStyle = ink(major ? 0.7 : 0.25);
    const len = major ? u * 3 : u * 1.4;
    ctx.fillRect(xOf(k), base - len, 1, len);
    if (major) {
      ctx.font = `${Math.round(u * 1.5)}px ${MONO}`;
      ctx.fillStyle = ink(0.45);
      ctx.textAlign = 'center';
      ctx.fillText(String(Math.round(k)), xOf(k), base + u * 3);
    }
  }
  ctx.textAlign = 'left';
  ctx.fillStyle = ink(0.2);
  ctx.fillRect(m, base, span, 1);
  // stations: short marks above the scale, the tuned one brighter
  for (const g of LIVE_GENRES) {
    const on = g.slug === s.current_genre;
    ctx.fillStyle = ink(on ? 0.95 : 0.35);
    ctx.fillRect(xOf(g.frequencyMhz) - 1, base - u * 7, 2, u * (on ? 3 : 1.6));
  }
  // needle (accent), with a soft signal wobble when off-station
  const wob = (1 - s.signal_strength) * Math.sin(t * 23) * u * 0.6;
  const nx = xOf(s.frequency_mhz) + wob;
  ctx.fillStyle = f.accent;
  ctx.fillRect(nx - u * 0.18, base - u * 11, u * 0.36, u * 14);
  // big station + frequency
  ctx.fillStyle = ink(0.95);
  ctx.font = `200 ${Math.round(u * 12)}px ${LIGHT}`;
  ctx.textAlign = 'left';
  ctx.fillText(s.frequency_mhz.toFixed(1), m - u * 0.6, f.h * 0.78);
  // signal strength as a row of ticks (no text)
  for (let i = 0; i < 20; i++) {
    ctx.fillStyle = i / 20 < s.signal_strength ? ink(0.8) : ink(0.12);
    ctx.fillRect(f.w - m - (20 - i) * u * 1.4, f.h * 0.78 - u * 2.2, u * 0.7, u * 2.2);
  }
}

// ── 5. Mono Rings: concentric rings breathe with the level; the beat ring is the accent
function monoRings(f: MinimalFrame) {
  const { ctx, s } = f;
  clear(f);
  header(f);
  footer(f);
  const u = unit(f);
  const cx = f.w / 2;
  const cy = f.h / 2 + u;
  const R = Math.min(f.w, f.h) * 0.34;
  const lv = level(s.scope_wave);
  const rings = 14;
  for (let i = 1; i <= rings; i++) {
    const k = i / rings;
    const wob = 1 + Math.sin(f.t * 1.4 + i * 0.7) * 0.012 + lv * 0.05 * k;
    ctx.strokeStyle = ink(0.08 + 0.5 * (1 - k));
    ctx.lineWidth = Math.max(1, u * 0.14);
    ctx.beginPath();
    ctx.arc(cx, cy, R * k * wob, 0, Math.PI * 2);
    ctx.stroke();
  }
  // the beat: one accent ring expanding from the centre each beat
  const ph = beatPhase(f);
  ctx.strokeStyle = f.accent;
  ctx.globalAlpha = 1 - ph;
  ctx.lineWidth = Math.max(1.5, u * 0.35);
  ctx.beginPath();
  ctx.arc(cx, cy, R * (0.08 + ph * 0.95), 0, Math.PI * 2);
  ctx.stroke();
  ctx.globalAlpha = 1;
  ctx.fillStyle = ink(0.95);
  ctx.font = `300 ${Math.round(u * 6)}px ${LIGHT}`;
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  ctx.fillText(s.frequency_mhz.toFixed(1), cx, cy);
  ctx.textAlign = 'left';
  ctx.textBaseline = 'alphabetic';
}

// ── 6. Mono Type: the station as type; one accent dot keeps the beat ─────────
function monoType(f: MinimalFrame) {
  const { ctx, s } = f;
  clear(f);
  const u = unit(f);
  const m = margin(f);
  // huge light frequency
  ctx.fillStyle = ink(0.95);
  ctx.font = `200 ${Math.round(Math.min(f.h * 0.42, u * 30))}px ${LIGHT}`;
  ctx.textBaseline = 'alphabetic';
  const big = s.frequency_mhz.toFixed(1);
  ctx.fillText(big, m - u * 1.2, f.h * 0.56);
  const bwid = ctx.measureText(big).width;
  ctx.font = `${Math.round(u * 2.2)}px ${MONO}`;
  ctx.fillStyle = ink(0.5);
  ctx.fillText('MHz', m + bwid + u, f.h * 0.56);
  // station, genre line
  ctx.font = `400 ${Math.round(u * 3.6)}px ${LIGHT}`;
  ctx.fillStyle = ink(0.9);
  ctx.fillText(s.station_name, m, f.h * 0.56 + u * 7);
  ctx.font = `${Math.round(u * 1.9)}px ${MONO}`;
  ctx.fillStyle = ink(0.45);
  ctx.fillText(`${genre(s)}  ·  ${bpm(s)} BPM  ·  ${(s.current_key || '').toUpperCase()}  ·  ${(s.section_name || '').toUpperCase()}  ·  BAR ${s.bar_counter}`, m, f.h * 0.56 + u * 11.5);
  // beat dot (accent) + four-on-the-floor counter
  const beats = Math.floor((f.t * bpm(s)) / 60);
  const ph = beatPhase(f);
  for (let i = 0; i < 4; i++) {
    const on = beats % 4 === i;
    ctx.fillStyle = on ? f.accent : ink(0.2);
    const r = on ? u * (0.9 + (1 - ph) * 0.5) : u * 0.6;
    ctx.beginPath();
    ctx.arc(f.w - m - (3 - i) * u * 3.2, m + u * 0.6, r, 0, Math.PI * 2);
    ctx.fill();
  }
  ctx.font = `${Math.round(u * 1.9)}px ${MONO}`;
  ctx.fillStyle = ink(0.55);
  ctx.fillText('NF-01', m, m + u * 1.4);
  // dj log, wrapped to two lines at the bottom
  ctx.fillStyle = ink(0.4);
  const words = s.dj_log.split(/\s+/);
  const lines: string[] = [];
  let cur = '';
  for (const w of words) {
    const test = cur ? `${cur} ${w}` : w;
    if (ctx.measureText(test).width > f.w - 2 * m) {
      lines.push(cur);
      cur = w;
      if (lines.length === 2) break;
    } else cur = test;
  }
  if (lines.length < 2 && cur) lines.push(cur);
  lines.forEach((l, i) => ctx.fillText(l, m, f.h - m - (lines.length - 1 - i) * u * 2.8));
}


// ── 7. Mono Deck: bold type + one big ridgeline + a step row ────────────────
// Top: the genre and the frequency in heavy display type. Middle: a ridgeline
// (one spectrum snapshot per row, stacked in depth, hidden lines removed); the
// newest ridge in front is the accent. Bottom: 16 steps of the bar (current step
// in the accent) and L/R level bars.
const DISPLAY = "'Orbitron', 'Helvetica Neue', system-ui, sans-serif";
const RIDGE_ROWS = 26;
const RIDGE_COLS = 96;
const ridges = new Float32Array(RIDGE_ROWS * RIDGE_COLS); // row 0 = newest
let ridgeLast = -1;

function ridgeFromSpectrum(energy: number) {
  const row = new Float32Array(RIDGE_COLS);
  for (let c = 0; c < RIDGE_COLS; c++) {
    const x = c / (RIDGE_COLS - 1);
    const win = Math.exp(-Math.pow((x - 0.5) / 0.2, 2)); // energy gathers in the middle
    const band = Math.min(BANDS - 1, 2 + Math.floor(Math.abs(x - 0.5) * 2 * 40));
    const v = spec[band] * (0.6 + Math.random() * 0.7) + Math.random() * 0.08 * (0.4 + energy);
    row[c] = Math.min(1, v * win * 1.25 + Math.random() * 0.012);
  }
  // light smoothing so the ridges read as lines, not noise
  for (let k = 0; k < 2; k++) for (let c = 1; c < RIDGE_COLS - 1; c++) row[c] = (row[c - 1] + row[c] * 2 + row[c + 1]) / 4;
  return row;
}

function drawRidges(f: MinimalFrame, x: number, y: number, w: number, h: number) {
  const { ctx } = f;
  const u = unit(f);
  const amp = h * 0.42;
  const rowGap = (h - amp * 0.35) / (RIDGE_ROWS - 1);
  // far (oldest, top) → near (newest, bottom); each ridge is filled with the background
  // to hide the ones behind it
  for (let r = RIDGE_ROWS - 1; r >= 0; r--) {
    const depth = 1 - r / (RIDGE_ROWS - 1); // 0 far … 1 near
    const scale = 0.78 + depth * 0.22;
    const rw = w * scale;
    const rx = x + (w - rw) / 2;
    const base = y + amp * 0.35 + (RIDGE_ROWS - 1 - r) * rowGap;
    ctx.beginPath();
    ctx.moveTo(rx, base);
    for (let c = 0; c < RIDGE_COLS; c++) {
      ctx.lineTo(rx + (c / (RIDGE_COLS - 1)) * rw, base - ridges[r * RIDGE_COLS + c] * amp * scale);
    }
    ctx.lineTo(rx + rw, base);
    ctx.fillStyle = BG;
    ctx.fill();
    ctx.strokeStyle = r === 0 ? f.accent : ink(0.18 + 0.7 * depth);
    ctx.lineWidth = r === 0 ? Math.max(2, u * 0.32) : Math.max(1, u * 0.16);
    ctx.stroke();
  }
}

/**
 * 3D inset: a slowly turning wireframe sphere whose surface is pushed out by the
 * spectrum (latitude → frequency band) and swells on each beat. Front lines bright,
 * back lines faint; the equator is the accent.
 */
const SPH_LAT = 13;
const SPH_LON = 20;
const SPH_SEG = 56;
function drawDeckSphere(f: MinimalFrame, cx: number, cy: number, R: number) {
  const { ctx, t } = f;
  const u = unit(f);
  const ph = beatPhase(f);
  const pulse = 1 + Math.pow(1 - ph, 3) * 0.07;
  const rotY = t * 0.35;
  const tilt = 0.42;
  const cosY = Math.cos(rotY), sinY = Math.sin(rotY);
  const cosX = Math.cos(tilt), sinX = Math.sin(tilt);
  const cam = 3.2;
  const lv = level(f.s.scope_wave);
  const radius = (theta: number, phi: number) => {
    // organic blob: smooth 3D "noise" from a few drifting sine fields on the unit
    // sphere (no seams at the poles), lumps grow with the music
    const nx = Math.sin(theta) * Math.cos(phi);
    const ny = Math.cos(theta);
    const nz = Math.sin(theta) * Math.sin(phi);
    const n1 = Math.sin(nx * 2.1 + t * 0.6) * Math.sin(ny * 2.4 - t * 0.45) * Math.sin(nz * 1.9 + t * 0.5);
    const n2 = Math.sin(nx * 4.3 - t * 0.9 + ny * 1.7) * Math.cos(nz * 3.8 + t * 0.7);
    const n3 = Math.sin((nx + ny + nz) * 6.5 + t * 1.6);
    const b0 = Math.min(BANDS - 3, 6 + Math.floor((theta / Math.PI) * 36));
    const v = Math.min(0.8, (spec[b0] + spec[b0 + 1] + spec[b0 + 2]) / 3);
    const lump = n1 * 0.22 + n2 * (0.07 + lv * 0.12) + n3 * v * 0.06;
    return pulse * (0.86 + lump + v * 0.12);
  };
  const proj = (theta: number, phi: number) => {
    const r = radius(theta, phi);
    let x = r * Math.sin(theta) * Math.cos(phi);
    let y = r * Math.cos(theta);
    let z = r * Math.sin(theta) * Math.sin(phi);
    // rotate around Y, then tilt around X
    const x1 = x * cosY + z * sinY;
    const z1 = -x * sinY + z * cosY;
    const y2 = y * cosX - z1 * sinX;
    const z2 = y * sinX + z1 * cosX;
    x = x1; y = y2; z = z2;
    const k = cam / (cam - z);
    return [cx + x * R * k * 0.8, cy - y * R * k * 0.8, z] as const;
  };
  // collect segments into depth buckets so each bucket is one stroke
  const BUCKETS = 5;
  const paths: Path2D[] = Array.from({ length: BUCKETS }, () => new Path2D());
  const accent = new Path2D();
  const seg = (a: readonly [number, number, number], b: readonly [number, number, number], target?: Path2D) => {
    const zMid = (a[2] + b[2]) / 2; // -1.2 back … +1.2 front
    const bi = Math.max(0, Math.min(BUCKETS - 1, Math.floor(((zMid + 1.1) / 2.2) * BUCKETS)));
    const p = target ?? paths[bi];
    p.moveTo(a[0], a[1]);
    p.lineTo(b[0], b[1]);
  };
  for (let i = 1; i < SPH_LAT; i++) {
    const theta = (i / SPH_LAT) * Math.PI;
    const isEq = i === Math.floor(SPH_LAT / 2);
    let prev = proj(theta, 0);
    for (let j = 1; j <= SPH_SEG; j++) {
      const cur = proj(theta, (j / SPH_SEG) * Math.PI * 2);
      seg(prev, cur, isEq && (prev[2] + cur[2]) / 2 > -0.2 ? accent : undefined);
      prev = cur;
    }
  }
  for (let i = 0; i < SPH_LON; i++) {
    const phi = (i / SPH_LON) * Math.PI * 2;
    let prev = proj(0.0001, phi);
    for (let j = 1; j <= SPH_SEG / 2; j++) {
      const cur = proj((j / (SPH_SEG / 2)) * Math.PI, phi);
      seg(prev, cur);
      prev = cur;
    }
  }
  ctx.lineWidth = Math.max(1, u * 0.14);
  paths.forEach((p, i) => {
    ctx.strokeStyle = ink(0.06 + (i / (BUCKETS - 1)) * 0.72);
    ctx.stroke(p);
  });
  ctx.strokeStyle = f.accent;
  ctx.lineWidth = Math.max(1.5, u * 0.3);
  ctx.stroke(accent);
}

function monoDeck(f: MinimalFrame) {
  const { ctx, s, t } = f;
  clear(f);
  spectrum(s.scope_wave);
  const u = unit(f);
  const m = margin(f);
  const W = f.w - 2 * m;

  if (t - ridgeLast > 1 / 12 || t < ridgeLast) {
    ridgeLast = t;
    ridges.copyWithin(RIDGE_COLS, 0, RIDGE_COLS * (RIDGE_ROWS - 1));
    ridges.set(ridgeFromSpectrum(s.energy), 0);
  }

  // ── bold type ──
  ctx.textBaseline = 'alphabetic';
  ctx.textAlign = 'left';
  ctx.fillStyle = ink(0.95);
  const g = genre(s);
  let gs = u * 6.4;
  ctx.font = `800 ${Math.round(gs)}px ${DISPLAY}`;
  const maxG = W * 0.9;
  const gw = ctx.measureText(g).width;
  if (gw > maxG) {
    gs *= maxG / gw;
    ctx.font = `800 ${Math.round(gs)}px ${DISPLAY}`;
  }
  ctx.fillText(g, m, m + gs);
  ctx.font = `${Math.round(u * 1.7)}px ${MONO}`;
  ctx.fillStyle = ink(0.45);
  ctx.fillText(`${bpm(s)} BPM`, m, m + gs + u * 3.2);


  // ── ridgeline (left) + 3D sphere (right) ──
  const ry = m + u * 15;
  const rh = f.h - m - ry - u * 8;
  const ridgeW = W * 0.6;
  drawRidges(f, m, ry, ridgeW, rh);
  const colX = m + ridgeW + u * 4;
  const colW = f.w - m - colX;
  drawDeckSphere(f, colX + colW / 2, ry + rh * 0.5, Math.min(colW, rh) * 0.5);

  // ── steps + levels ──
  const sy = f.h - m - u * 2.2;
  const sh = u * 2.2;
  const beats = (t * bpm(s)) / 60;
  const step = Math.floor((beats * 4) % 16);
  const stepsW = W * 0.66;
  const cw = stepsW / 16;
  for (let i = 0; i < 16; i++) {
    const cx = m + i * cw;
    if (i === step) ctx.fillStyle = f.accent;
    else if (i < step) ctx.fillStyle = ink(i % 4 === 0 ? 0.85 : 0.55);
    else ctx.fillStyle = ink(i % 4 === 0 ? 0.22 : 0.1);
    ctx.fillRect(cx, sy, cw - u * 0.5, sh);
  }
  const lx = m + stepsW + u * 3;
  const lw = f.w - m - lx;
  ;[s.meter_l, s.meter_r].forEach((lv, i) => {
    const y = sy + i * (sh / 2 + u * 0.1);
    ctx.fillStyle = ink(0.1);
    ctx.fillRect(lx, y, lw, sh / 2 - u * 0.2);
    ctx.fillStyle = ink(0.9);
    ctx.fillRect(lx, y, lw * Math.min(1, lv), sh / 2 - u * 0.2);
  });
}

export const MINIMAL_LAYOUTS = {
  'Mono Deck': monoDeck,
  'Mono Wave': monoWave,
  'Mono Scope': monoScope,
  'Mono Spectrum': monoSpectrum,
  'Mono Dial': monoDial,
  'Mono Rings': monoRings,
  'Mono Type': monoType,
} as const;
