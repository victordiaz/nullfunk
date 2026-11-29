import { BAND_PAGES, type RadioControls, type RadioSnapshot } from './store';
import { FM_MAX, FM_MIN, GENRE_BPM, RADIO_STATIONS } from './stations';

/**
 * The radio's display. The canvas maps 1:1 onto the 180 × 120 mm (3:2) screen of
 * the NF-01 model (≈ 13.3 px per mm). "NF-01" is the layout designed for it; the
 * older strip layouts (made for a 2048 × 448 display) are kept as alternates and
 * drawn letterboxed. Pick them in the debug panel (Display).
 */
export const SCREEN_W = 2400;
export const SCREEN_H = 1600;
/** Size of the legacy strip layouts, drawn offscreen and letterboxed into the screen. */
const LW = 2048;
const LH = 448;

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
  ctx.fillRect(0, 0, ctx.canvas.width, ctx.canvas.height);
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
    ctx.fillRect(Math.random() * ctx.canvas.width, Math.random() * ctx.canvas.height, 3, 3);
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
  const W = LW - X - 24;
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
  ctx.fillText(`${s.frequency_mhz.toFixed(1)}`, LW - 150, 56);
  ctx.fillStyle = p.dim;
  ctx.font = `30px ${UI}`;
  ctx.fillText('MHz', LW - 40, 62);
  ctx.textAlign = 'left';

  const { spec: sp, peaks: pk } = spectrum(s.scope_wave, c.gain);
  const x0 = 110;
  const x1 = LW - 110;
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
  for (const [x, v, l] of [[40, s.meter_l, 'L'], [LW - 80, s.meter_r, 'R']] as const) {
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
  const x1 = LW - 70;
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
  for (let y = 0; y < LH; y += 4) ctx.fillRect(0, y, LW, 2);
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
  if (w <= LW - 80) {
    ctx.fillText(name, 40, 190);
  } else {
    // marquee for long names
    const gap = 160;
    const off = (t * 160) % (w + gap);
    ctx.save();
    ctx.beginPath();
    ctx.rect(0, 0, LW, LH);
    ctx.clip();
    ctx.fillText(name, 40 - off, 190);
    ctx.fillText(name, 40 - off + w + gap, 190);
    ctx.restore();
  }
  ctx.globalAlpha = 1;
  // thin progress line through the 8-bar section
  const progress = (s.bar_counter % 8) / 8;
  ctx.fillStyle = p.ghost;
  ctx.fillRect(40, 330, LW - 80, 6);
  ctx.fillStyle = p.main;
  ctx.fillRect(40, 330, (LW - 80) * progress, 6);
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
  ctx.fillRect(0, 0, LW, LH);
  const cx = LW / 2;
  const cy = LH / 2;
  const R = LH * 0.42;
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
  ctx.fillText(`X–Y  ·  ${s.section_name}`, LW - 30, 44);
  ctx.fillText(`GAIN ×${(0.4 + c.gain * 1.2).toFixed(1)}`, LW - 30, 92);
  ctx.textAlign = 'left';
}

// ── NF-01 layout (designed for the 3:2 screen) ─────────────────────────────
const WAVE_BARS = 112;
const waveLevels = new Float32Array(WAVE_BARS);
let activePreset = -1;
/** Which preset key (0–5) is lit, shown on the screen's preset strip; −1 = none. */
export function setActivePreset(i: number) {
  activePreset = i;
}

/**
 * Station header, big frequency, a symmetric bar waveform (the look of the product
 * render), meters, preset strip and the DJ log ticker.
 */
function nf01Layout(f: Frame) {
  const { ctx, s, c, t, p } = f;
  const W = SCREEN_W;
  const M = 96; // margin
  clear(ctx);
  // faint warm vignette, like an OLED behind glass
  const g = ctx.createRadialGradient(W / 2, SCREEN_H * 0.5, 80, W / 2, SCREEN_H * 0.5, W * 0.62);
  g.addColorStop(0, 'rgba(255,140,60,0.07)');
  g.addColorStop(1, 'rgba(0,0,0,0)');
  ctx.fillStyle = g;
  ctx.fillRect(0, 0, W, SCREEN_H);

  // header: station + frequency
  ctx.textBaseline = 'alphabetic';
  ctx.textAlign = 'left';
  ctx.fillStyle = p.label;
  ctx.font = `40px ${MONO}`;
  ctx.fillText(`NF-01  ·  ${s.section_name}  ·  BAR ${String(s.bar_counter).padStart(3, '0')}`, M, M + 34);
  ctx.fillStyle = p.text;
  fitText(ctx, s.station_name, W * 0.56, 104, UI, '700');
  ctx.fillText(s.station_name, M, M + 160);
  ctx.fillStyle = p.label;
  ctx.font = `44px ${UI}`;
  const bpm = GENRE_BPM[s.current_genre];
  ctx.fillText(`${s.current_genre.replace(/-/g, ' ').toUpperCase()}   ·   ${s.current_key.toUpperCase()}   ·   ${bpm} BPM`, M, M + 236);

  ctx.textAlign = 'right';
  ctx.font = `700 196px ${DIGITS}`;
  ctx.fillStyle = p.main;
  ctx.globalAlpha = 0.55 + 0.45 * s.signal_strength;
  ctx.fillText(s.frequency_mhz.toFixed(1), W - M, M + 186);
  ctx.globalAlpha = 1;
  ctx.fillStyle = p.dim;
  ctx.font = `46px ${UI}`;
  ctx.fillText('MHz', W - M, M + 246);
  // signal bars under the frequency
  bars(ctx, p, W - M - 330, M + 236, 9, Math.round(s.signal_strength * 9), 26, 12, 14, 52);
  ctx.textAlign = 'left';

  // divider
  ctx.fillStyle = p.ghost;
  ctx.fillRect(M, 392, W - 2 * M, 3);

  // waveform: mirrored vertical bars from the scope, with a slow envelope
  const top = 440;
  const bottom = 1200;
  const cy = (top + bottom) / 2;
  const half = (bottom - top) / 2;
  const wave = s.scope_wave;
  const span = W - 2 * M;
  const step = span / WAVE_BARS;
  const barW = Math.max(4, step * 0.42);
  const gain = 0.6 + c.volume * 0.8;
  for (let i = 0; i < WAVE_BARS; i++) {
    const a = Math.floor((i / WAVE_BARS) * wave.length);
    const b = Math.floor(((i + 1) / WAVE_BARS) * wave.length);
    let peak = 0;
    for (let k = a; k < b; k++) peak = Math.max(peak, Math.abs(wave[k] ?? 0));
    const x = i / (WAVE_BARS - 1);
    const env = 0.25 + 0.75 * Math.pow(Math.sin(Math.PI * x), 1.4) * (0.75 + 0.25 * Math.sin(t * 0.9 + x * 7));
    const target = Math.min(1, peak * env * gain);
    waveLevels[i] = Math.max(target, waveLevels[i] * 0.9);
  }
  ctx.save();
  ctx.shadowColor = p.main;
  ctx.shadowBlur = 28;
  for (let i = 0; i < WAVE_BARS; i++) {
    const v = waveLevels[i];
    const h = 6 + v * half;
    const x = M + i * step + (step - barW) / 2;
    const grad = ctx.createLinearGradient(0, cy - h, 0, cy + h);
    grad.addColorStop(0, p.accentA);
    grad.addColorStop(0.5, p.text);
    grad.addColorStop(1, p.accentA);
    ctx.fillStyle = v > 0.05 ? grad : p.dim;
    ctx.globalAlpha = 0.35 + 0.65 * s.signal_strength;
    ctx.fillRect(x, cy - h, barW, h * 2);
  }
  ctx.restore();
  ctx.globalAlpha = 1;
  ctx.fillStyle = p.dim;
  ctx.fillRect(M, cy - 2, span, 4);

  // meters
  const my = 1270;
  ctx.fillStyle = p.label;
  ctx.font = `38px ${UI}`;
  ctx.fillText('L', M, my + 30);
  ctx.fillText('R', M, my + 96);
  hbar(ctx, p, M + 50, my, 880, 34, s.meter_l);
  hbar(ctx, p, M + 50, my + 66, 880, 34, s.meter_r);
  ctx.fillText(`VOL ${Math.round(c.volume * 100)}`, M + 960, my + 30);
  ctx.fillText(`ENERGY ${Math.round(s.energy * 100)}`, M + 960, my + 96);

  // preset strip, mirrors the six keys
  const px0 = W - M - 6 * 118 + 18;
  for (let i = 0; i < 6; i++) {
    const x = px0 + i * 118;
    const on = i === activePreset;
    ctx.fillStyle = on ? p.main : p.ghost;
    ctx.fillRect(x, my - 4, 100, 104);
    ctx.fillStyle = on ? '#000' : p.dim;
    ctx.font = `700 58px ${UI}`;
    ctx.textAlign = 'center';
    ctx.fillText(String(i + 1), x + 50, my + 70);
    ctx.textAlign = 'left';
  }

  // DJ log ticker
  ctx.fillStyle = p.ghost;
  ctx.fillRect(M, 1430, W - 2 * M, 3);
  ticker(f, M, 1500, W - 2 * M, 44, p.label);
  staticSnow(f);
}

export const LAYOUTS = {
  'NF-01': nf01Layout,
  Classic: classic,
  Spectrum: spectrumLayout,
  'Tuning dial': dialLayout,
  Terminal: terminalLayout,
  Minimal: minimalLayout,
  Phosphor: phosphorLayout,
} as const;
export type LayoutName = keyof typeof LAYOUTS;

// legacy strip layouts render here, then get letterboxed into the 3:2 screen
let strip: CanvasRenderingContext2D | null = null;
function stripCtx() {
  if (!strip) {
    const cv = document.createElement('canvas');
    cv.width = LW;
    cv.height = LH;
    strip = cv.getContext('2d')!;
  }
  return strip;
}

export function drawScreen(
  ctx: Ctx,
  s: RadioSnapshot,
  c: RadioControls,
  time: number,
  layout: LayoutName = 'NF-01',
  palette: Palette = PALETTES.Amber,
) {
  const native = layout === 'NF-01';
  const target = native ? ctx : stripCtx();
  // layouts with persistence (Phosphor) fade the previous frame: start clean on switch
  if (lastLayout.get(target) !== layout) {
    lastLayout.set(target, layout);
    clear(target);
  }
  LAYOUTS[layout]({ ctx: target, s, c, t: time, p: palette });
  if (!native) {
    clear(ctx);
    const h = (SCREEN_W / LW) * LH;
    ctx.drawImage(target.canvas, 0, (SCREEN_H - h) / 2, SCREEN_W, h);
  }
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
  const x = ctx.canvas.width - 300;
  const y = 60;
  ctx.fillStyle = '#000';
  ctx.fillRect(x - 16, y - 34, 270, 68);
  ctx.textBaseline = 'middle';
  ctx.textAlign = 'left';
  ctx.font = `700 50px ${UI}`;
  if (recording) {
    if (Math.sin(t * 6) > -0.3) {
      ctx.fillStyle = '#ff3b30';
      ctx.beginPath();
      ctx.arc(x + 20, y, 17, 0, Math.PI * 2);
      ctx.fill();
    }
    ctx.fillStyle = '#ff6a60';
    ctx.fillText('REC', x + 54, y + 2);
  } else {
    ctx.fillStyle = p.label;
    ctx.fillRect(x + 4, y - 16, 32, 32);
    ctx.fillText('STOP', x + 54, y + 2);
  }
}
const lastLayout = new WeakMap<Ctx, LayoutName>();
