import { BAND_PAGES, type RadioControls, type RadioSnapshot } from './store';
import { FM_MAX, FM_MIN, GENRE_BPM, RADIO_STATIONS } from './stations';

/**
 * The radio's display. The canvas maps 1:1 onto the 217 × 47 mm screen of the
 * model (≈ 9.4 px per mm). Several layouts and palettes are available as
 * design explorations; pick them in the debug panel (Display).
 */
export const SCREEN_W = 2048;
export const SCREEN_H = 448;

// ── palettes ────────────────────────────────────────────────────────────────
export interface Palette {
  /** main lit segments */
  main: string;
  /** secondary / dimmer elements */
  dim: string;
  /** unlit segments (barely visible) */
  ghost: string;
  /** bright text */
  text: string;
  /** labels */
  label: string;
  /** two accent colours for traces */
  accentA: string;
  accentB: string;
}

export const PALETTES: Record<string, Palette> = {
  'LCD green': { main: '#45ff80', dim: '#1f7a3e', ghost: '#0b2a16', text: '#dcefe4', label: '#7d8a83', accentA: '#ffb347', accentB: '#5aa9ff' },
  Amber: { main: '#ffb02e', dim: '#8a5410', ghost: '#2a1904', text: '#ffe2b0', label: '#9a7a52', accentA: '#ff6a2e', accentB: '#ffd86e' },
  Ice: { main: '#9fd8ff', dim: '#3a6a8c', ghost: '#0c1c28', text: '#eef7ff', label: '#7d93a6', accentA: '#ffffff', accentB: '#6aa8ff' },
  'VFD cyan': { main: '#3ff6e6', dim: '#147a72', ghost: '#062824', text: '#d8fffb', label: '#6f9e99', accentA: '#ff4fd8', accentB: '#5effa4' },
  'Red alert': { main: '#ff3b30', dim: '#7a1712', ghost: '#2a0705', text: '#ffd6d2', label: '#a0625d', accentA: '#ffb347', accentB: '#ff8a80' },
  White: { main: '#f4f4f0', dim: '#7a7a76', ghost: '#1c1c1b', text: '#ffffff', label: '#8f8f8a', accentA: '#c8c8c4', accentB: '#9a9a96' },
};

const DIGITS = "'Orbitron', 'DIN Alternate', sans-serif";
const UI = "'DIN Alternate', 'DIN Condensed', 'Helvetica Neue', sans-serif";
const MONO = "'SF Mono', ui-monospace, Menlo, Monaco, monospace";

let fontReady = false;
export async function loadScreenFont() {
  if (fontReady) return;
  const face = new FontFace('Orbitron', `url(${import.meta.env.BASE_URL}fonts/Orbitron.ttf)`, { weight: '400 900' });
  await face.load();
  document.fonts.add(face);
  fontReady = true;
}

// ── shared helpers ─────────────────────────────────────────────────────────
type Ctx = CanvasRenderingContext2D;
interface Frame {
  ctx: Ctx;
  s: RadioSnapshot;
  c: RadioControls;
  t: number;
  p: Palette;
}

function clear(ctx: Ctx) {
  ctx.globalAlpha = 1;
  ctx.fillStyle = '#000';
  ctx.fillRect(0, 0, SCREEN_W, SCREEN_H);
}

function fitText(ctx: Ctx, text: string, maxW: number, size: number, font: string, weight = '') {
  ctx.font = `${weight} ${size}px ${font}`;
  const w = ctx.measureText(text).width;
  if (w > maxW) ctx.font = `${weight} ${Math.floor((size * maxW) / w)}px ${font}`;
}

function bars(ctx: Ctx, p: Palette, x: number, y: number, n: number, lit: number, w: number, gap: number, hMin: number, hMax: number) {
  for (let i = 0; i < n; i++) {
    const h = hMin + ((hMax - hMin) * i) / (n - 1);
    ctx.fillStyle = i < lit ? p.main : p.ghost;
    ctx.fillRect(x + i * (w + gap), y - h, w, h);
  }
}

function hbar(ctx: Ctx, p: Palette, x: number, y: number, w: number, h: number, v: number, color = p.main) {
  ctx.fillStyle = p.ghost;
  ctx.fillRect(x, y, w, h);
  ctx.fillStyle = color;
  ctx.fillRect(x, y, Math.max(0, Math.min(1, v)) * w, h);
}

function scope(ctx: Ctx, p: Palette, wave: number[], x: number, y: number, w: number, h: number) {
  const traces: [string, number, number][] = [
    [p.accentA, 1, 0],
    [p.accentB, 0.7, 7],
    [p.main, 0.45, 15],
  ];
  ctx.lineWidth = 3;
  ctx.lineJoin = 'round';
  for (const [color, amp, shift] of traces) {
    ctx.strokeStyle = color;
    ctx.beginPath();
    for (let i = 0; i < wave.length; i++) {
      const v = wave[(i + shift) % wave.length] * amp;
      const px = x + (i / (wave.length - 1)) * w;
      const py = y + h / 2 - v * (h / 2);
      if (i === 0) ctx.moveTo(px, py);
      else ctx.lineTo(px, py);
    }
    ctx.stroke();
  }
  ctx.strokeStyle = p.label;
  ctx.lineWidth = 1.5;
  ctx.beginPath();
  ctx.moveTo(x, y + h / 2);
  ctx.lineTo(x + w, y + h / 2);
  ctx.stroke();
}

/** Big frequency digits in a box, condensed to fit. */
function bigFrequency(f: Frame, x: number, y: number, maxW: number, size: number) {
  const { ctx, s, p } = f;
  const freq = s.frequency_mhz.toFixed(1);
  ctx.font = `700 ${size}px ${DIGITS}`;
  const sx = Math.min(0.78, maxW / ctx.measureText(freq).width);
  ctx.save();
  ctx.translate(x, y);
  ctx.scale(sx, 1);
  ctx.textAlign = 'left';
  ctx.fillStyle = p.main;
  ctx.globalAlpha = 0.55 + 0.45 * s.signal_strength;
  ctx.fillText(freq, 0, 0);
  ctx.restore();
  ctx.globalAlpha = 1;
  return ctx.measureText(freq).width * sx;
}

function ticker(f: Frame, x: number, y: number, w: number, size = 28, color?: string) {
  const { ctx, s, c, t, p } = f;
  ctx.save();
  ctx.beginPath();
  ctx.rect(x, y - size, w, size * 2);
  ctx.clip();
  ctx.fillStyle = color ?? p.dim;
  ctx.font = `${size}px ${UI}`;
  const msg = `${s.dj_log}   ·   VOL ${Math.round(c.volume * 100)}   ·   BAL ${Math.round((c.balance - 0.5) * 200)}   ·   `;
  const mw = ctx.measureText(msg).width;
  ctx.fillText(msg + msg + msg, x - ((t * 90) % mw), y);
  ctx.restore();
}

function staticSnow(f: Frame) {
  const { ctx, s, p } = f;
  if (s.radio_static <= 0.25) return;
  const n = Math.floor(s.radio_static * 900);
  ctx.fillStyle = p.dim;
  for (let i = 0; i < n; i++) {
    ctx.globalAlpha = Math.random() * s.radio_static;
    ctx.fillRect(Math.random() * SCREEN_W, Math.random() * SCREEN_H, 3, 3);
  }
  ctx.globalAlpha = 1;
}

// simple DFT of the scope wave → smoothed spectrum with peak hold
const SPEC_BANDS = 48;
const spec = new Float32Array(SPEC_BANDS);
const peaks = new Float32Array(SPEC_BANDS);
function spectrum(wave: number[], gain: number) {
  const N = wave.length;
  for (let b = 0; b < SPEC_BANDS; b++) {
    // log-spaced bins over 1..N/2
    const k = Math.max(1, Math.round(Math.pow(N / 2, b / (SPEC_BANDS - 1))));
    let re = 0;
    let im = 0;
    for (let n = 0; n < N; n++) {
      const a = (2 * Math.PI * k * n) / N;
      re += wave[n] * Math.cos(a);
      im -= wave[n] * Math.sin(a);
    }
    // tilt so upper bands read on screen (pink-ish compensation)
    const tilt = 1 + b / 10;
    const mag = Math.min(1, (Math.sqrt(re * re + im * im) / (N / 2)) * (1.6 + gain * 2) * tilt);
    spec[b] = Math.max(mag, spec[b] * 0.86);
    peaks[b] = Math.max(spec[b], peaks[b] - 0.012);
  }
  return { spec, peaks };
}

// ── layouts ────────────────────────────────────────────────────────────────
/** Original layout (without band letters): big frequency + paged info panel. */
function classic(f: Frame) {
  const { ctx, s, c, p } = f;
  clear(ctx);
  ctx.textBaseline = 'middle';
  const w = bigFrequency(f, 40, 232, 1000, 410);
  ctx.fillStyle = p.dim;
  ctx.font = `44px ${UI}`;
  ctx.fillText('MHz', Math.min(40 + w + 18, 1060), 372);

  const X = 1123;
  const W = SCREEN_W - X - 24;
  ctx.textAlign = 'left';
  ctx.fillStyle = p.label;
  ctx.font = `28px ${UI}`;
  ctx.fillText(`RADIO-ACTIVE  ·  ${s.section_name}  ·  BAR ${s.bar_counter}`, X, 52);
  BAND_PAGES.forEach((pg, i) => {
    const tx = X + W - 390 + i * 130;
    ctx.fillStyle = i === c.band ? p.main : p.ghost;
    ctx.fillRect(tx, 34, 110, 34);
    ctx.fillStyle = i === c.band ? '#000' : p.dim;
    ctx.font = `24px ${UI}`;
    ctx.textAlign = 'center';
    ctx.fillText(pg, tx + 55, 52);
    ctx.textAlign = 'left';
  });

  if (c.band === 0) {
    ctx.fillStyle = p.text;
    fitText(ctx, s.station_name, W - 260, 84, UI);
    ctx.fillText(s.station_name, X, 140);
    ctx.fillStyle = p.label;
    ctx.font = `30px ${UI}`;
    ctx.fillText(`${s.current_genre.replace(/-/g, ' ').toUpperCase()}  ·  ${s.current_key.toUpperCase()}`, X, 196);
    bars(ctx, p, X + W - 230, 180, 9, Math.round(s.signal_strength * 9), 18, 7, 18, 84);
    ctx.fillStyle = p.label;
    ctx.font = `22px ${UI}`;
    ctx.fillText('SIGNAL', X + W - 230, 205);
    scope(ctx, p, s.scope_wave, X, 232, W - 260, 120);
    ctx.fillText('L', X + W - 230, 262);
    ctx.fillText('R', X + W - 230, 306);
    hbar(ctx, p, X + W - 200, 250, 200, 22, s.meter_l);
    hbar(ctx, p, X + W - 200, 294, 200, 22, s.meter_r);
  } else if (c.band === 1) {
    ctx.fillStyle = p.text;
    ctx.font = `40px ${UI}`;
    ctx.fillText(`SCOPE  ×${(0.4 + c.gain * 1.2).toFixed(1)}`, X, 116);
    scope(ctx, p, s.scope_wave, X, 140, W, 220);
  } else {
    const rows: [string, number][] = [
      ['ENERGY', s.energy],
      ['MOOD', s.mood_macro],
      ['SPACE', s.space_macro],
      ['AMBIENCE', s.ambience],
      ['TAPE WEAR', s.tape_wear],
      ['STATIC', s.radio_static],
    ];
    rows.forEach(([label, v], i) => {
      const rx = X + (i % 2) * (W / 2 + 10);
      const ry = 120 + Math.floor(i / 2) * 82;
      ctx.fillStyle = p.label;
      ctx.font = `26px ${UI}`;
      ctx.fillText(label, rx, ry);
      hbar(ctx, p, rx, ry + 18, W / 2 - 30, 22, v, label === 'STATIC' ? p.accentA : p.main);
    });
  }
  ticker(f, X, 404, W);
  staticSnow(f);
}

/** Spectrum analyser across the screen, station + frequency on top. */
function spectrumLayout(f: Frame) {
  const { ctx, s, c, p } = f;
  clear(ctx);
  ctx.textBaseline = 'middle';
  ctx.textAlign = 'left';
  ctx.fillStyle = p.text;
  fitText(ctx, s.station_name, 1100, 64, UI);
  ctx.fillText(s.station_name, 40, 56);
  ctx.fillStyle = p.main;
  ctx.font = `700 64px ${DIGITS}`;
  ctx.textAlign = 'right';
  ctx.fillText(`${s.frequency_mhz.toFixed(1)}`, SCREEN_W - 150, 56);
  ctx.fillStyle = p.dim;
  ctx.font = `30px ${UI}`;
  ctx.fillText('MHz', SCREEN_W - 40, 62);
  ctx.textAlign = 'left';

  const { spec: sp, peaks: pk } = spectrum(s.scope_wave, c.gain);
  const x0 = 110;
  const x1 = SCREEN_W - 110;
  const top = 112;
  const bottom = 400;
  const bw = (x1 - x0) / SPEC_BANDS;
  const segs = 18;
  const segH = (bottom - top) / segs;
  for (let b = 0; b < SPEC_BANDS; b++) {
    const lit = Math.round(sp[b] * segs);
    for (let k = 0; k < segs; k++) {
      ctx.fillStyle = k < lit ? (k > segs * 0.8 ? p.accentA : k > segs * 0.6 ? p.accentB : p.main) : p.ghost;
      ctx.fillRect(x0 + b * bw + 3, bottom - (k + 1) * segH + 3, bw - 6, segH - 5);
    }
    const pkY = bottom - Math.round(pk[b] * segs) * segH;
    ctx.fillStyle = p.text;
    ctx.fillRect(x0 + b * bw + 3, pkY - 3, bw - 6, 4);
  }
  // vertical L/R meters at the edges
  for (const [x, v, l] of [[40, s.meter_l, 'L'], [SCREEN_W - 80, s.meter_r, 'R']] as const) {
    const lit = Math.round(v * segs);
    for (let k = 0; k < segs; k++) {
      ctx.fillStyle = k < lit ? p.main : p.ghost;
      ctx.fillRect(x, bottom - (k + 1) * segH + 3, 40, segH - 5);
    }
    ctx.fillStyle = p.label;
    ctx.font = `24px ${UI}`;
    ctx.fillText(l, x + 12, 424);
  }
  ctx.fillStyle = p.label;
  ctx.font = `24px ${UI}`;
  ctx.fillText(`${s.current_genre.replace(/-/g, ' ').toUpperCase()}  ·  ${s.section_name}`, x0, 430);
  staticSnow(f);
}

/** Analog tuning dial with every station marked and a glowing needle. */
function dialLayout(f: Frame) {
  const { ctx, s, t, p } = f;
  clear(ctx);
  ctx.textBaseline = 'middle';
  const x0 = 70;
  const x1 = SCREEN_W - 70;
  const scaleY = 250;
  const fx = (mhz: number) => x0 + ((mhz - FM_MIN) / (FM_MAX - FM_MIN)) * (x1 - x0);

  // station name + readout
  ctx.textAlign = 'left';
  ctx.fillStyle = p.text;
  fitText(ctx, s.signal_strength > 0.5 ? s.station_name : '— SEARCHING —', 1300, 70, UI);
  ctx.fillText(s.signal_strength > 0.5 ? s.station_name : '— SEARCHING —', x0, 62);
  ctx.textAlign = 'right';
  ctx.fillStyle = p.main;
  ctx.font = `700 70px ${DIGITS}`;
  ctx.fillText(s.frequency_mhz.toFixed(1), x1 - 110, 62);
  ctx.fillStyle = p.dim;
  ctx.font = `32px ${UI}`;
  ctx.fillText('MHz', x1, 68);
  ctx.textAlign = 'left';

  // scale
  ctx.strokeStyle = p.dim;
  ctx.lineWidth = 2;
  for (let m = 88; m <= 108; m += 0.5) {
    const x = fx(m);
    const major = Math.abs(m - Math.round(m)) < 0.01 && Math.round(m) % 2 === 0;
    ctx.beginPath();
    ctx.moveTo(x, scaleY - (major ? 34 : 16));
    ctx.lineTo(x, scaleY);
    ctx.stroke();
    if (major) {
      ctx.fillStyle = p.label;
      ctx.font = `26px ${UI}`;
      ctx.textAlign = 'center';
      ctx.fillText(String(Math.round(m)), x, scaleY + 30);
      ctx.textAlign = 'left';
    }
  }
  ctx.strokeStyle = p.dim;
  ctx.beginPath();
  ctx.moveTo(x0, scaleY);
  ctx.lineTo(x1, scaleY);
  ctx.stroke();

  // station markers, alternating label rows so they don't collide
  RADIO_STATIONS.forEach((st, i) => {
    const x = fx(st.frequency_mhz);
    const near = Math.abs(st.frequency_mhz - s.frequency_mhz) < 0.15;
    ctx.fillStyle = near ? p.main : p.dim;
    ctx.beginPath();
    ctx.arc(x, scaleY - 50, near ? 9 : 6, 0, Math.PI * 2);
    ctx.fill();
    ctx.save();
    ctx.translate(x, i % 2 ? 360 : 330);
    ctx.fillStyle = near ? p.text : p.label;
    ctx.font = `${near ? 24 : 20}px ${UI}`;
    ctx.textAlign = 'center';
    ctx.fillText(st.name.split(' ')[0], 0, 0);
    ctx.restore();
  });

  // needle with glow
  const nx = fx(s.frequency_mhz);
  ctx.save();
  ctx.shadowColor = p.accentA;
  ctx.shadowBlur = 24;
  ctx.fillStyle = p.accentA;
  ctx.fillRect(nx - 3, 120, 6, 200);
  ctx.restore();

  // lock indicator
  ctx.fillStyle = p.label;
  ctx.font = `24px ${UI}`;
  ctx.fillText('LOCK', x0, 420);
  hbar(ctx, p, x0 + 80, 408, 320, 22, s.signal_strength);
  ctx.fillText(`STATIC ${Math.round(s.radio_static * 100)}%`, x0 + 440, 420);
  const blink = Math.sin(t * 6) > 0 ? p.main : p.ghost;
  ctx.fillStyle = s.signal_strength > 0.9 ? p.main : blink;
  ctx.beginPath();
  ctx.arc(x1 - 20, 418, 12, 0, Math.PI * 2);
  ctx.fill();
}

/** Monospaced terminal readout with a blinking cursor. */
function terminalLayout(f: Frame) {
  const { ctx, s, c, t, p } = f;
  clear(ctx);
  ctx.textBaseline = 'middle';
  ctx.textAlign = 'left';
  const L = 40;
  const lh = 50;
  ctx.font = `36px ${MONO}`;
  const meter = (v: number, n = 20) => '[' + '█'.repeat(Math.round(v * n)) + '·'.repeat(n - Math.round(v * n)) + ']';
  const bpm = GENRE_BPM[s.current_genre];
  const lines: [string, string][] = [
    [p.label, `nf-01:~$ tune --live`],
    [p.main, `> ${s.frequency_mhz.toFixed(1)} MHz  ${s.signal_strength > 0.6 ? 'LOCKED' : 'SEARCHING'}  sig ${meter(s.signal_strength, 12)}`],
    [p.text, `  station  ${s.station_name}`],
    [p.text, `  genre    ${s.current_genre}   key ${s.current_key}   ~${bpm} bpm`],
    [p.text, `  section  ${s.section_name.padEnd(10)} bar ${String(s.bar_counter).padStart(4, '0')}`],
    [p.main, `  L ${meter(s.meter_l)}  R ${meter(s.meter_r)}`],
    [p.dim, `  energy ${s.energy.toFixed(2)}  static ${s.radio_static.toFixed(2)}  vol ${Math.round(c.volume * 100)}`],
  ];
  lines.forEach(([col, txt], i) => {
    ctx.fillStyle = col;
    ctx.fillText(txt, L, 36 + i * lh);
  });
  // DJ log as the last prompt line, typed out
  const log = `> ${s.dj_log}`;
  const typed = log.slice(0, Math.floor((t * 24) % (log.length + 30)));
  ctx.fillStyle = p.accentB;
  ctx.fillText(typed, L, 36 + lines.length * lh);
  if (Math.sin(t * 8) > 0) {
    const cw = ctx.measureText(typed).width;
    ctx.fillStyle = p.main;
    ctx.fillRect(L + cw + 6, 36 + lines.length * lh - 18, 20, 36);
  }
  // scanline overlay for a CRT feel
  ctx.fillStyle = 'rgba(0,0,0,0.25)';
  for (let y = 0; y < SCREEN_H; y += 4) ctx.fillRect(0, y, SCREEN_W, 2);
}

/** Huge station name, small readout underneath. */
function minimalLayout(f: Frame) {
  const { ctx, s, t, p } = f;
  clear(ctx);
  ctx.textBaseline = 'middle';
  ctx.textAlign = 'left';
  const name = s.signal_strength > 0.5 ? s.station_name : '· · ·';
  ctx.font = `700 230px ${UI}`;
  const w = ctx.measureText(name).width;
  ctx.fillStyle = p.main;
  ctx.globalAlpha = 0.6 + 0.4 * s.signal_strength;
  if (w <= SCREEN_W - 80) {
    ctx.fillText(name, 40, 190);
  } else {
    // marquee for long names
    const gap = 160;
    const off = (t * 160) % (w + gap);
    ctx.save();
    ctx.beginPath();
    ctx.rect(0, 0, SCREEN_W, SCREEN_H);
    ctx.clip();
    ctx.fillText(name, 40 - off, 190);
    ctx.fillText(name, 40 - off + w + gap, 190);
    ctx.restore();
  }
  ctx.globalAlpha = 1;
  // thin progress line through the 8-bar section
  const progress = (s.bar_counter % 8) / 8;
  ctx.fillStyle = p.ghost;
  ctx.fillRect(40, 330, SCREEN_W - 80, 6);
  ctx.fillStyle = p.main;
  ctx.fillRect(40, 330, (SCREEN_W - 80) * progress, 6);
  ctx.fillStyle = p.label;
  ctx.font = `40px ${UI}`;
  ctx.fillText(`${s.frequency_mhz.toFixed(1)} MHz   ·   ${s.current_genre.replace(/-/g, ' ').toUpperCase()}   ·   ${s.current_key.toUpperCase()}   ·   ${s.section_name}`, 40, 395);
  staticSnow(f);
}

/** XY oscilloscope (Lissajous of the waveform) with phosphor persistence. */
function phosphorLayout(f: Frame) {
  const { ctx, s, c, p } = f;
  // fade the previous frame instead of clearing → afterglow
  ctx.globalAlpha = 1;
  ctx.fillStyle = 'rgba(0,0,0,0.18)';
  ctx.fillRect(0, 0, SCREEN_W, SCREEN_H);
  const cx = SCREEN_W / 2;
  const cy = SCREEN_H / 2;
  const R = SCREEN_H * 0.42;
  // graticule
  ctx.strokeStyle = p.ghost;
  ctx.lineWidth = 2;
  for (let i = -4; i <= 4; i++) {
    ctx.beginPath();
    ctx.moveTo(cx + i * R * 0.5, cy - R);
    ctx.lineTo(cx + i * R * 0.5, cy + R);
    ctx.stroke();
  }
  for (let i = -2; i <= 2; i++) {
    ctx.beginPath();
    ctx.moveTo(cx - R * 2, cy + i * R * 0.5);
    ctx.lineTo(cx + R * 2, cy + i * R * 0.5);
    ctx.stroke();
  }
  // trace: x = wave[n], y = wave[n + quarter]
  const w = s.scope_wave;
  const q = Math.floor(w.length / 4);
  ctx.strokeStyle = p.main;
  ctx.lineWidth = 3;
  ctx.shadowColor = p.main;
  ctx.shadowBlur = 12;
  ctx.beginPath();
  for (let i = 0; i < w.length; i++) {
    const x = cx + w[i] * R * 2 * (0.6 + c.balance * 0.8);
    const y = cy - w[(i + q) % w.length] * R;
    if (i === 0) ctx.moveTo(x, y);
    else ctx.lineTo(x, y);
  }
  ctx.stroke();
  ctx.shadowBlur = 0;
  // corner readouts
  ctx.textBaseline = 'middle';
  ctx.fillStyle = p.text;
  ctx.font = `700 44px ${DIGITS}`;
  ctx.textAlign = 'left';
  ctx.fillText(s.frequency_mhz.toFixed(1), 30, 44);
  ctx.fillStyle = p.label;
  ctx.font = `26px ${UI}`;
  ctx.fillText(s.station_name, 30, 92);
  ctx.textAlign = 'right';
  ctx.fillText(`X–Y  ·  ${s.section_name}`, SCREEN_W - 30, 44);
  ctx.fillText(`GAIN ×${(0.4 + c.gain * 1.2).toFixed(1)}`, SCREEN_W - 30, 92);
  ctx.textAlign = 'left';
}

export const LAYOUTS = {
  Classic: classic,
  Spectrum: spectrumLayout,
  'Tuning dial': dialLayout,
  Terminal: terminalLayout,
  Minimal: minimalLayout,
  Phosphor: phosphorLayout,
} as const;
export type LayoutName = keyof typeof LAYOUTS;

export function drawScreen(
  ctx: Ctx,
  s: RadioSnapshot,
  c: RadioControls,
  time: number,
  layout: LayoutName = 'Classic',
  palette: Palette = PALETTES['LCD green'],
) {
  // layouts with persistence (Phosphor) fade the previous frame: start clean on switch
  if (lastLayout.get(ctx) !== layout) {
    lastLayout.set(ctx, layout);
    clear(ctx);
  }
  LAYOUTS[layout]({ ctx, s, c, t: time, p: palette });
  transportBadge(ctx, time, palette);
}

/** "● REC" / "■ STOP" badge in the top-right corner, shared by all layouts. */
let transportState: { playing: boolean; recording: boolean } = { playing: true, recording: false };
export function setTransportState(t: { playing: boolean; recording: boolean }) {
  transportState = t;
}
function transportBadge(ctx: Ctx, t: number, p: Palette) {
  const { playing, recording } = transportState;
  if (!recording && playing) return;
  const x = SCREEN_W - 210;
  const y = 30;
  ctx.fillStyle = '#000';
  ctx.fillRect(x - 12, y - 24, 190, 48);
  ctx.textBaseline = 'middle';
  ctx.textAlign = 'left';
  ctx.font = `700 34px ${UI}`;
  if (recording) {
    if (Math.sin(t * 6) > -0.3) {
      ctx.fillStyle = '#ff3b30';
      ctx.beginPath();
      ctx.arc(x + 14, y, 12, 0, Math.PI * 2);
      ctx.fill();
    }
    ctx.fillStyle = '#ff6a60';
    ctx.fillText('REC', x + 38, y + 2);
  } else {
    ctx.fillStyle = p.label;
    ctx.fillRect(x + 4, y - 11, 22, 22);
    ctx.fillText('STOP', x + 38, y + 2);
  }
}
const lastLayout = new WeakMap<Ctx, LayoutName>();
