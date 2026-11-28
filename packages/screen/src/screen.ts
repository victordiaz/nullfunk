import { FM_MAX, FM_MIN, GENRE_BPM, GENRE_BY_SLUG, RADIO_STATIONS } from './genres';
import { createDefaultWorldState } from './store';
import type {
  LayoutName,
  Palette,
  PaletteName,
  RadioControls,
  RadioSnapshot,
  TransportState,
  WorldState,
} from './types';
import { BAND_PAGES } from './types';

/**
 * The NF-01 OLED display. The 2048 × 448 canvas maps 1:1 onto the 217 × 47 mm
 * hardware screen (~9.4 px/mm) and renders identically in both the 3D Web
 * viewer and the offline Android WebView faceplate.
 */
export const SCREEN_W = 2048;
export const SCREEN_H = 448;

// ── palettes ────────────────────────────────────────────────────────────────
export const PALETTES: Record<PaletteName, Palette> = {
  'LCD green': {
    main: '#45ff80',
    dim: '#1f7a3e',
    ghost: '#0b2a16',
    text: '#dcefe4',
    label: '#7d8a83',
    accentA: '#ffb347',
    accentB: '#5aa9ff',
  },
  Amber: {
    main: '#ffb02e',
    dim: '#8a5410',
    ghost: '#2a1904',
    text: '#ffe2b0',
    label: '#9a7a52',
    accentA: '#ff6a2e',
    accentB: '#ffd86e',
  },
  Ice: {
    main: '#9fd8ff',
    dim: '#3a6a8c',
    ghost: '#0c1c28',
    text: '#eef7ff',
    label: '#7d93a6',
    accentA: '#ffffff',
    accentB: '#6aa8ff',
  },
  'VFD cyan': {
    main: '#3ff6e6',
    dim: '#147a72',
    ghost: '#062824',
    text: '#d8fffb',
    label: '#6f9e99',
    accentA: '#ff4fd8',
    accentB: '#5effa4',
  },
  'Red alert': {
    main: '#ff3b30',
    dim: '#7a1712',
    ghost: '#2a0705',
    text: '#ffd6d2',
    label: '#a0625d',
    accentA: '#ffb347',
    accentB: '#ff8a80',
  },
  White: {
    main: '#f4f4f0',
    dim: '#7a7a76',
    ghost: '#1c1c1b',
    text: '#ffffff',
    label: '#8f8f8a',
    accentA: '#c8c8c4',
    accentB: '#9a9a96',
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
      fontReady = true;
      return true;
    } catch {
      fontPromise = null;
      return false;
    }
  })();
  return fontPromise;
}

// ── shared helpers ─────────────────────────────────────────────────────────
type Ctx = CanvasRenderingContext2D;

interface Frame {
  ctx: Ctx;
  s: RadioSnapshot;
  c: RadioControls;
  t: number;
  p: Palette;
  w: WorldState;
}

const DEFAULT_WORLD = createDefaultWorldState();

function clear(ctx: Ctx) {
  ctx.globalAlpha = 1;
  ctx.fillStyle = '#000';
  ctx.fillRect(0, 0, SCREEN_W, SCREEN_H);
}

function fitText(ctx: Ctx, text: string, maxW: number, size: number, font: string, weight = '') {
  ctx.font = `${weight} ${size}px ${font}`;
  const w = ctx.measureText(text).width;
  if (w > maxW && w > 0) {
    ctx.font = `${weight} ${Math.max(12, Math.floor((size * maxW) / w))}px ${font}`;
  }
}

function formatWeather(weather: WorldState['weather']): string {
  switch (weather) {
    case 'AshRain':
      return 'ASH RAIN';
    case 'DustWind':
      return 'DUST WIND';
    case 'IonosphereStorm':
      return 'ION STORM';
    default:
      return 'CLEAR';
  }
}

function formatWorldSummary(w: WorldState): string {
  const hh = typeof w.hour === 'number' ? String(w.hour).padStart(2, '0') : null;
  const mm = typeof w.minute === 'number' ? String(w.minute).padStart(2, '0') : null;
  const clock = hh && mm ? `${hh}:${mm} ` : '';
  return `D${w.day} · ${clock}${formatWeather(w.weather)} · KP ${w.solar_kp} · BAT ${w.battery_pct}%`;
}

function genreLabel(slug: RadioSnapshot['current_genre']): string {
  return (GENRE_BY_SLUG[slug]?.displayName ?? slug.replace(/-/g, ' ')).toUpperCase();
}

function genreBpm(s: RadioSnapshot): number {
  return Math.round(s.bpm ?? GENRE_BPM[s.current_genre] ?? 124);
}

function bars(
  ctx: Ctx,
  p: Palette,
  x: number,
  y: number,
  n: number,
  lit: number,
  w: number,
  gap: number,
  hMin: number,
  hMax: number,
) {
  for (let i = 0; i < n; i++) {
    const h = hMin + ((hMax - hMin) * i) / (n - 1);
    ctx.fillStyle = i < lit ? p.main : p.ghost;
    ctx.fillRect(x + i * (w + gap), y - h, w, h);
  }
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

function scope(ctx: Ctx, p: Palette, wave: number[], x: number, y: number, w: number, h: number) {
  if (!wave.length) return;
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
      const px = x + (i / Math.max(1, wave.length - 1)) * w;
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
  const rawW = ctx.measureText(freq).width || 1;
  const sx = Math.min(0.78, maxW / rawW);
  ctx.save();
  ctx.translate(x, y);
  ctx.scale(sx, 1);
  ctx.textAlign = 'left';
  ctx.fillStyle = p.main;
  ctx.globalAlpha = 0.55 + 0.45 * s.signal_strength;
  ctx.fillText(freq, 0, 0);
  ctx.restore();
  ctx.globalAlpha = 1;
  return rawW * sx;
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
  const mw = Math.max(1, ctx.measureText(msg).width);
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

function drawWorldBadges(ctx: Ctx, w: WorldState, p: Palette, x: number, y: number) {
  ctx.save();
  ctx.textBaseline = 'middle';
  ctx.textAlign = 'left';
  ctx.font = `22px ${MONO}`;
  const items: Array<{ label: string; color: string }> = [
    { label: `DAY ${w.day}`, color: p.label },
    {
      label: formatWeather(w.weather),
      color: w.weather === 'IonosphereStorm' ? p.accentA : p.text,
    },
    {
      label: `KP ${w.solar_kp}`,
      color: w.solar_kp >= 6 ? p.accentA : p.dim,
    },
    {
      label: `BAT ${w.battery_pct}%`,
      color: w.battery_pct <= 25 ? p.accentA : p.main,
    },
  ];
  let cx = x;
  for (const item of items) {
    const tw = ctx.measureText(item.label).width;
    ctx.fillStyle = p.ghost;
    ctx.fillRect(cx, y - 15, tw + 18, 30);
    ctx.fillStyle = item.color;
    ctx.fillText(item.label, cx + 9, y + 1);
    cx += tw + 26;
  }
  ctx.restore();
}

function waveRms(wave: number[]): number {
  if (!wave.length) return 0;
  let sum = 0;
  for (let i = 0; i < wave.length; i++) sum += wave[i] * wave[i];
  return Math.min(1, Math.sqrt(sum / wave.length) * 1.8);
}

// simple DFT of the scope wave → smoothed spectrum with peak hold
const SPEC_BANDS = 48;
const spec = new Float32Array(SPEC_BANDS);
const peaks = new Float32Array(SPEC_BANDS);
function spectrum(wave: number[], gain: number) {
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

// ── 1. Classic layout ──────────────────────────────────────────────────────
function classic(f: Frame) {
  const { ctx, s, c, p, w } = f;
  clear(ctx);
  ctx.textBaseline = 'middle';
  const freqW = bigFrequency(f, 40, 214, 980, 395);
  ctx.fillStyle = p.dim;
  ctx.font = `44px ${UI}`;
  ctx.textAlign = 'left';
  ctx.fillText('MHz', Math.min(40 + freqW + 18, 1030), 348);

  // WorldState telemetry bar under the big frequency
  drawWorldBadges(ctx, w, p, 44, 412);

  const X = 1110;
  const W = SCREEN_W - X - 24;
  ctx.textAlign = 'left';
  ctx.fillStyle = p.label;
  ctx.font = `26px ${UI}`;
  ctx.fillText(`NF-01  ·  ${s.section_name}  ·  BAR ${s.bar_counter}  ·  ${genreBpm(s)} BPM`, X, 52);
  BAND_PAGES.forEach((pg, i) => {
    const tx = X + W - 360 + i * 122;
    ctx.fillStyle = i === c.band ? p.main : p.ghost;
    ctx.fillRect(tx, 34, 108, 34);
    ctx.fillStyle = i === c.band ? '#000' : p.dim;
    ctx.font = `22px ${UI}`;
    ctx.textAlign = 'center';
    ctx.fillText(pg, tx + 54, 52);
    ctx.textAlign = 'left';
  });

  if (c.band === 0) {
    ctx.fillStyle = p.text;
    fitText(ctx, s.station_name, W - 260, 76, UI);
    ctx.fillText(s.station_name, X, 138);
    ctx.fillStyle = p.label;
    ctx.font = `28px ${UI}`;
    ctx.fillText(`${genreLabel(s.current_genre)}  ·  ${s.current_key.toUpperCase()}`, X, 194);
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
  ticker(f, X, 412, W);
  staticSnow(f);
}

// ── 2. Spectrum layout ─────────────────────────────────────────────────────
function spectrumLayout(f: Frame) {
  const { ctx, s, c, p, w } = f;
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
  const bottom = 396;
  const bw = (x1 - x0) / SPEC_BANDS;
  const segs = 18;
  const segH = (bottom - top) / segs;
  for (let b = 0; b < SPEC_BANDS; b++) {
    const lit = Math.round(sp[b] * segs);
    for (let k = 0; k < segs; k++) {
      ctx.fillStyle =
        k < lit ? (k > segs * 0.8 ? p.accentA : k > segs * 0.6 ? p.accentB : p.main) : p.ghost;
      ctx.fillRect(x0 + b * bw + 3, bottom - (k + 1) * segH + 3, bw - 6, segH - 5);
    }
    const pkY = bottom - Math.round(pk[b] * segs) * segH;
    ctx.fillStyle = p.text;
    ctx.fillRect(x0 + b * bw + 3, pkY - 3, bw - 6, 4);
  }
  for (const [x, v, l] of [
    [40, s.meter_l, 'L'],
    [SCREEN_W - 80, s.meter_r, 'R'],
  ] as const) {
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
  ctx.fillText(
    `${genreLabel(s.current_genre)}  ·  ${s.current_key.toUpperCase()}  ·  ${genreBpm(s)} BPM  ·  ${s.section_name}`,
    x0,
    424,
  );
  ctx.textAlign = 'right';
  ctx.fillStyle = p.dim;
  ctx.font = `22px ${MONO}`;
  ctx.fillText(formatWorldSummary(w), x1, 424);
  ctx.textAlign = 'left';
  staticSnow(f);
}

// ── 3. Tuning dial layout (28 stations) ────────────────────────────────────
const SHORT_GENRE_TAGS: Record<string, string> = {
  ambient: 'AMB',
  'dark-ambient': 'DARK',
  drone: 'DRN',
  classical: 'CLS',
  'neo-classical': 'NEO',
  'lofi-hiphop': 'LOFI',
  jazz: 'JAZZ',
  'bossa-nova': 'BOS',
  'soul-funk': 'FUNK',
  'berlin-techno': 'BLN',
  'minimal-techno': 'MIN',
  'dub-techno': 'DUBT',
  'reggae-dub': 'DUB',
  'acid-house': 'ACID',
  house: 'HSE',
  'deep-house': 'DEEP',
  downtempo: 'DOWN',
  'melodic-techno': 'MELO',
  afrobeat: 'AFRO',
  synthwave: 'SYNT',
  vaporwave: 'VAPR',
  rock: 'ROCK',
  shoegaze: 'GAZE',
  'post-rock': 'POST',
  trap: 'TRAP',
  dubstep: 'STEP',
  'drum-and-bass': 'DNB',
  'liquid-dnb': 'LIQ',
};

function dialLayout(f: Frame) {
  const { ctx, s, t, p, w } = f;
  clear(ctx);
  ctx.textBaseline = 'middle';
  const x0 = 70;
  const x1 = SCREEN_W - 70;
  const scaleY = 232;
  const fx = (mhz: number) => x0 + ((mhz - FM_MIN) / (FM_MAX - FM_MIN)) * (x1 - x0);

  ctx.textAlign = 'left';
  ctx.fillStyle = p.text;
  const headline = s.signal_strength > 0.5 ? s.station_name : '— SEARCHING —';
  fitText(ctx, headline, 1260, 68, UI);
  ctx.fillText(headline, x0, 58);

  ctx.fillStyle = p.label;
  ctx.font = `26px ${UI}`;
  ctx.fillText(`${genreLabel(s.current_genre)}  ·  ${s.current_key.toUpperCase()}  ·  ${genreBpm(s)} BPM`, x0, 108);

  ctx.textAlign = 'right';
  ctx.fillStyle = p.main;
  ctx.font = `700 68px ${DIGITS}`;
  ctx.fillText(s.frequency_mhz.toFixed(1), x1 - 110, 58);
  ctx.fillStyle = p.dim;
  ctx.font = `30px ${UI}`;
  ctx.fillText('MHz', x1, 64);
  ctx.textAlign = 'left';

  // FM tick scale
  ctx.strokeStyle = p.dim;
  ctx.lineWidth = 2;
  for (let m = 88; m <= 108; m += 0.5) {
    const x = fx(m);
    const major = Math.abs(m - Math.round(m)) < 0.01 && Math.round(m) % 2 === 0;
    ctx.beginPath();
    ctx.moveTo(x, scaleY - (major ? 30 : 14));
    ctx.lineTo(x, scaleY);
    ctx.stroke();
    if (major) {
      ctx.fillStyle = p.label;
      ctx.font = `24px ${UI}`;
      ctx.textAlign = 'center';
      ctx.fillText(String(Math.round(m)), x, scaleY + 26);
      ctx.textAlign = 'left';
    }
  }
  ctx.strokeStyle = p.dim;
  ctx.beginPath();
  ctx.moveTo(x0, scaleY);
  ctx.lineTo(x1, scaleY);
  ctx.stroke();

  // All 28 station markers with 3-row staggered concise tags
  RADIO_STATIONS.forEach((st, i) => {
    const x = fx(st.frequency_mhz);
    const near = Math.abs(st.frequency_mhz - s.frequency_mhz) < 0.16;
    ctx.fillStyle = near ? p.main : p.dim;
    ctx.beginPath();
    ctx.arc(x, scaleY - 46, near ? 8 : 5, 0, Math.PI * 2);
    ctx.fill();
    const rowY = 294 + (i % 3) * 28;
    ctx.fillStyle = near ? p.text : p.label;
    ctx.font = `${near ? '700 22' : '18'}px ${MONO}`;
    ctx.textAlign = 'center';
    ctx.fillText(SHORT_GENRE_TAGS[st.genre] ?? st.genre.slice(0, 4).toUpperCase(), x, rowY);
  });
  ctx.textAlign = 'left';

  // glowing needle
  const nx = fx(s.frequency_mhz);
  ctx.save();
  ctx.shadowColor = p.accentA;
  ctx.shadowBlur = 24;
  ctx.fillStyle = p.accentA;
  ctx.fillRect(nx - 3, 134, 6, 152);
  ctx.restore();

  // bottom lock + world status bar
  ctx.fillStyle = p.label;
  ctx.font = `24px ${UI}`;
  ctx.fillText('LOCK', x0, 418);
  hbar(ctx, p, x0 + 78, 406, 260, 22, s.signal_strength);
  ctx.fillText(`STATIC ${Math.round(s.radio_static * 100)}%`, x0 + 365, 418);
  ctx.textAlign = 'right';
  ctx.fillStyle = p.dim;
  ctx.font = `22px ${MONO}`;
  ctx.fillText(formatWorldSummary(w), x1 - 54, 418);
  ctx.textAlign = 'left';

  const blink = Math.sin(t * 6) > 0 ? p.main : p.ghost;
  ctx.fillStyle = s.signal_strength > 0.9 ? p.main : blink;
  ctx.beginPath();
  ctx.arc(x1 - 20, 418, 12, 0, Math.PI * 2);
  ctx.fill();
}

// ── 4. Terminal layout ─────────────────────────────────────────────────────
function terminalLayout(f: Frame) {
  const { ctx, s, c, t, p, w } = f;
  clear(ctx);
  ctx.textBaseline = 'middle';
  ctx.textAlign = 'left';
  const L = 40;
  const lh = 48;
  ctx.font = `32px ${MONO}`;
  const meter = (v: number, n = 18) =>
    '[' + '█'.repeat(Math.round(Math.max(0, Math.min(1, v)) * n)) + '·'.repeat(n - Math.round(Math.max(0, Math.min(1, v)) * n)) + ']';
  const bpm = genreBpm(s);
  const lines: [string, string][] = [
    [p.label, `nf-01:~$ tune --live   # ${formatWorldSummary(w)}`],
    [
      p.main,
      `> ${s.frequency_mhz.toFixed(1)} MHz  ${s.signal_strength > 0.6 ? 'LOCKED' : 'SEARCHING'}  sig ${meter(s.signal_strength, 12)}`,
    ],
    [p.text, `  station  ${s.station_name}`],
    [p.text, `  genre    ${s.current_genre}   key ${s.current_key}   ~${bpm} bpm`],
    [p.text, `  section  ${s.section_name.padEnd(10)} bar ${String(s.bar_counter).padStart(4, '0')}   tape ${Math.round(s.tape_wear * 100)}%   rain ${Math.round(s.ambience * 100)}%`],
    [p.main, `  L ${meter(s.meter_l)}  R ${meter(s.meter_r)}`],
    [
      p.dim,
      `  energy ${s.energy.toFixed(2)}  static ${s.radio_static.toFixed(2)}  vol ${Math.round(c.volume * 100)}%`,
    ],
  ];
  lines.forEach(([col, txt], i) => {
    ctx.fillStyle = col;
    ctx.fillText(txt, L, 34 + i * lh);
  });
  const log = `> ${s.dj_log}`;
  const typed = log.slice(0, Math.floor((t * 24) % (log.length + 30)));
  ctx.fillStyle = p.accentB;
  ctx.fillText(typed, L, 34 + lines.length * lh);
  if (Math.sin(t * 8) > 0) {
    const cw = ctx.measureText(typed).width;
    ctx.fillStyle = p.main;
    ctx.fillRect(L + cw + 6, 34 + lines.length * lh - 16, 18, 32);
  }
  ctx.fillStyle = 'rgba(0,0,0,0.25)';
  for (let y = 0; y < SCREEN_H; y += 4) ctx.fillRect(0, y, SCREEN_W, 2);
}

// ── 5. Minimal layout ──────────────────────────────────────────────────────
function minimalLayout(f: Frame) {
  const { ctx, s, t, p, w } = f;
  clear(ctx);
  ctx.textBaseline = 'middle';
  ctx.textAlign = 'left';
  const name = s.signal_strength > 0.5 ? s.station_name : '· · ·';
  ctx.font = `700 220px ${UI}`;
  const tw = ctx.measureText(name).width;
  ctx.fillStyle = p.main;
  ctx.globalAlpha = 0.6 + 0.4 * s.signal_strength;
  if (tw <= SCREEN_W - 80) {
    ctx.fillText(name, 40, 186);
  } else {
    const gap = 160;
    const off = (t * 160) % (tw + gap);
    ctx.save();
    ctx.beginPath();
    ctx.rect(0, 0, SCREEN_W, SCREEN_H);
    ctx.clip();
    ctx.fillText(name, 40 - off, 186);
    ctx.fillText(name, 40 - off + tw + gap, 186);
    ctx.restore();
  }
  ctx.globalAlpha = 1;
  const progress = (s.bar_counter % 8) / 8;
  ctx.fillStyle = p.ghost;
  ctx.fillRect(40, 328, SCREEN_W - 80, 6);
  ctx.fillStyle = p.main;
  ctx.fillRect(40, 328, (SCREEN_W - 80) * progress, 6);
  ctx.fillStyle = p.label;
  ctx.font = `36px ${UI}`;
  ctx.fillText(
    `${s.frequency_mhz.toFixed(1)} MHz   ·   ${genreLabel(s.current_genre)}   ·   ${s.current_key.toUpperCase()}   ·   ${s.section_name}`,
    40,
    395,
  );
  ctx.textAlign = 'right';
  ctx.fillStyle = p.dim;
  ctx.font = `24px ${MONO}`;
  ctx.fillText(formatWorldSummary(w), SCREEN_W - 40, 395);
  ctx.textAlign = 'left';
  staticSnow(f);
}

// ── 6. Phosphor layout ─────────────────────────────────────────────────────
function phosphorLayout(f: Frame) {
  const { ctx, s, c, p, w } = f;
  ctx.globalAlpha = 1;
  ctx.fillStyle = 'rgba(0,0,0,0.18)';
  ctx.fillRect(0, 0, SCREEN_W, SCREEN_H);
  const cx = SCREEN_W / 2;
  const cy = SCREEN_H / 2;
  const R = SCREEN_H * 0.42;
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
  const wave = s.scope_wave;
  if (wave.length) {
    const q = Math.floor(wave.length / 4);
    ctx.strokeStyle = p.main;
    ctx.lineWidth = 3;
    ctx.shadowColor = p.main;
    ctx.shadowBlur = 12;
    ctx.beginPath();
    for (let i = 0; i < wave.length; i++) {
      const x = cx + wave[i] * R * 2 * (0.6 + c.balance * 0.8);
      const y = cy - wave[(i + q) % wave.length] * R;
      if (i === 0) ctx.moveTo(x, y);
      else ctx.lineTo(x, y);
    }
    ctx.stroke();
    ctx.shadowBlur = 0;
  }
  ctx.textBaseline = 'middle';
  ctx.fillStyle = p.text;
  ctx.font = `700 44px ${DIGITS}`;
  ctx.textAlign = 'left';
  ctx.fillText(`${s.frequency_mhz.toFixed(1)} MHz`, 30, 44);
  ctx.fillStyle = p.label;
  ctx.font = `26px ${UI}`;
  ctx.fillText(s.station_name, 30, 92);
  ctx.fillStyle = p.dim;
  ctx.font = `20px ${MONO}`;
  ctx.fillText(formatWorldSummary(w), 30, SCREEN_H - 34);

  ctx.textAlign = 'right';
  ctx.fillStyle = p.label;
  ctx.font = `26px ${UI}`;
  ctx.fillText(`X–Y  ·  ${genreLabel(s.current_genre)}  ·  ${s.section_name}`, SCREEN_W - 30, 44);
  ctx.fillText(`GAIN ×${(0.4 + c.gain * 1.2).toFixed(1)}`, SCREEN_W - 30, 92);
  ctx.textAlign = 'left';
}

// ── 7. OP-1 Rig layout (Tape Reels + Ballistic VU + Speaker Cone) ──────────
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

  // Magnetic tape pack ring (radius driven by tapeFill)
  const hubR = outerR * 0.34;
  const packR = hubR + (outerR * 0.92 - hubR) * tapeFill;
  ctx.fillStyle = p.ghost;
  ctx.beginPath();
  ctx.arc(0, 0, packR, 0, Math.PI * 2);
  ctx.fill();

  ctx.strokeStyle = p.dim;
  ctx.lineWidth = 2;
  for (let r = hubR + 8; r < packR; r += 9) {
    ctx.beginPath();
    ctx.arc(0, 0, r, 0, Math.PI * 2);
    ctx.stroke();
  }

  // Outer reel flange
  ctx.strokeStyle = p.main;
  ctx.lineWidth = 3.5;
  ctx.beginPath();
  ctx.arc(0, 0, outerR, 0, Math.PI * 2);
  ctx.stroke();

  // Rotating 3-spoke OP-1 cassette hub
  ctx.rotate(angle + flutter);
  ctx.strokeStyle = p.text;
  ctx.lineWidth = 4;
  for (let k = 0; k < 3; k++) {
    const a = (k * Math.PI * 2) / 3;
    ctx.beginPath();
    ctx.moveTo(Math.cos(a) * (hubR * 0.45), Math.sin(a) * (hubR * 0.45));
    ctx.lineTo(Math.cos(a) * (outerR * 0.86), Math.sin(a) * (outerR * 0.86));
    ctx.stroke();

    // Cutout mounting hole dot
    const ha = a + Math.PI / 3;
    ctx.fillStyle = p.accentB;
    ctx.beginPath();
    ctx.arc(Math.cos(ha) * (outerR * 0.62), Math.sin(ha) * (outerR * 0.62), 6, 0, Math.PI * 2);
    ctx.fill();
  }

  // Center spindle hub
  ctx.fillStyle = '#000';
  ctx.strokeStyle = p.main;
  ctx.lineWidth = 3;
  ctx.beginPath();
  ctx.arc(0, 0, hubR * 0.55, 0, Math.PI * 2);
  ctx.fill();
  ctx.stroke();

  ctx.restore();
}

function op1RigLayout(f: Frame) {
  const { ctx, s, t, p, w } = f;
  clear(ctx);
  const st = getOp1State(ctx, t);
  const dt = Math.max(0, Math.min(0.1, t - st.lastTime));
  st.lastTime = t;

  const bpm = genreBpm(s);
  const speed = (bpm / 120) * (0.65 + s.energy * 1.65);
  // tape_wear shifts reel balance & introduces wow/flutter
  const balance = 0.25 + 0.5 * (0.5 + 0.5 * Math.sin(t * 0.08 + s.tape_wear * 2.4));
  const fillL = 0.35 + (1 - balance) * 0.6;
  const fillR = 0.35 + balance * 0.6;
  const flutter = Math.sin(t * 17) * s.tape_wear * 0.08;
  st.reelAngL += (dt * speed * 2.1) / fillL;
  st.reelAngR += (dt * speed * 2.1) / fillR;

  // Ballistic VU needle smoothing
  const rawVu = Math.min(1, (s.meter_l + s.meter_r) * 0.58 + waveRms(s.scope_wave) * 0.25);
  const k = rawVu > st.vuLevel ? 0.34 : 0.12;
  st.vuLevel += (rawVu - st.vuLevel) * k;

  // ── Module 1: Dual Tape Deck (x: 28..668) ──
  ctx.strokeStyle = p.ghost;
  ctx.lineWidth = 2;
  ctx.strokeRect(28, 26, 640, 396);
  ctx.fillStyle = p.label;
  ctx.font = `20px ${MONO}`;
  ctx.textBaseline = 'middle';
  ctx.textAlign = 'left';
  ctx.fillText(`TAPE DECK  ·  WEAR ${Math.round(s.tape_wear * 100)}%`, 48, 54);

  const reelY = 205;
  const reelLX = 186;
  const reelRX = 510;
  const reelR = 114;

  // Connecting magnetic tape path over lower capstans + read head
  ctx.strokeStyle = p.accentA;
  ctx.lineWidth = 3;
  ctx.beginPath();
  ctx.moveTo(reelLX - reelR * 0.55, reelY + reelR * 0.72);
  ctx.lineTo(148, 362);
  ctx.lineTo(548, 362);
  ctx.lineTo(reelRX + reelR * 0.55, reelY + reelR * 0.72);
  ctx.stroke();

  // Guide rollers & tape head block
  for (const gx of [148, 548]) {
    ctx.fillStyle = p.dim;
    ctx.beginPath();
    ctx.arc(gx, 362, 10, 0, Math.PI * 2);
    ctx.fill();
  }
  ctx.fillStyle = p.ghost;
  ctx.strokeStyle = p.main;
  ctx.lineWidth = 2;
  ctx.fillRect(306, 344, 84, 34);
  ctx.strokeRect(306, 344, 84, 34);
  ctx.fillStyle = p.text;
  ctx.font = `18px ${MONO}`;
  ctx.textAlign = 'center';
  ctx.fillText('HEAD', 348, 362);

  drawTapeReel(ctx, p, reelLX, reelY, reelR, fillL, st.reelAngL, flutter);
  drawTapeReel(ctx, p, reelRX, reelY, reelR, fillR, st.reelAngR, -flutter * 0.8);

  // ── Module 2: Ballistic Analog VU Meter (x: 690..1120) ──
  const vuX = 690;
  const vuW = 430;
  ctx.strokeStyle = p.ghost;
  ctx.lineWidth = 2;
  ctx.strokeRect(vuX, 26, vuW, 396);
  ctx.fillStyle = p.label;
  ctx.font = `20px ${MONO}`;
  ctx.textAlign = 'left';
  ctx.fillText('ANALOG VU', vuX + 20, 54);

  const pivX = vuX + vuW / 2;
  const pivY = 338;
  const arcR = 175;
  const startA = -Math.PI * 0.78;
  const endA = -Math.PI * 0.22;
  const redStartA = startA + (endA - startA) * 0.76;

  // Normal arc & red overload arc
  ctx.strokeStyle = p.dim;
  ctx.lineWidth = 6;
  ctx.beginPath();
  ctx.arc(pivX, pivY, arcR, startA, redStartA);
  ctx.stroke();

  ctx.strokeStyle = p.accentA;
  ctx.lineWidth = 7;
  ctx.beginPath();
  ctx.arc(pivX, pivY, arcR, redStartA, endA);
  ctx.stroke();

  // Ticks & dB marks
  const marks = ['-20', '-10', '-5', '-3', '0', '+3'];
  marks.forEach((m, i) => {
    const frac = i / (marks.length - 1);
    const a = startA + frac * (endA - startA);
    const r0 = arcR - 14;
    const r1 = arcR + 10;
    ctx.strokeStyle = frac >= 0.76 ? p.accentA : p.text;
    ctx.lineWidth = 2.5;
    ctx.beginPath();
    ctx.moveTo(pivX + Math.cos(a) * r0, pivY + Math.sin(a) * r0);
    ctx.lineTo(pivX + Math.cos(a) * r1, pivY + Math.sin(a) * r1);
    ctx.stroke();

    ctx.fillStyle = frac >= 0.76 ? p.accentA : p.label;
    ctx.font = `18px ${MONO}`;
    ctx.textAlign = 'center';
    ctx.fillText(m, pivX + Math.cos(a) * (arcR + 28), pivY + Math.sin(a) * (arcR + 28));
  });

  // Ballistic needle
  const needleA = startA + st.vuLevel * (endA - startA);
  ctx.save();
  ctx.strokeStyle = st.vuLevel > 0.82 ? p.accentA : p.main;
  ctx.shadowColor = st.vuLevel > 0.82 ? p.accentA : p.main;
  ctx.shadowBlur = 12;
  ctx.lineWidth = 4;
  ctx.beginPath();
  ctx.moveTo(pivX, pivY);
  ctx.lineTo(pivX + Math.cos(needleA) * (arcR - 4), pivY + Math.sin(needleA) * (arcR - 4));
  ctx.stroke();
  ctx.restore();

  // Pivot cap & peak LED
  ctx.fillStyle = p.text;
  ctx.beginPath();
  ctx.arc(pivX, pivY, 12, 0, Math.PI * 2);
  ctx.fill();

  const peakLit = st.vuLevel > 0.82;
  ctx.fillStyle = peakLit ? p.accentA : p.ghost;
  ctx.beginPath();
  ctx.arc(vuX + vuW - 34, 54, 10, 0, Math.PI * 2);
  ctx.fill();

  // Mini stereo L/R bars at bottom of VU card
  ctx.fillStyle = p.label;
  ctx.font = `18px ${MONO}`;
  ctx.textAlign = 'left';
  ctx.fillText('L', vuX + 20, 382);
  ctx.fillText('R', vuX + 20, 406);
  hbar(ctx, p, vuX + 44, 374, vuW - 68, 14, s.meter_l, p.main);
  hbar(ctx, p, vuX + 44, 398, vuW - 68, 14, s.meter_r, p.accentB);

  // ── Module 3: Pulsing Acoustic Speaker (x: 1142..1492) ──
  const spX = 1142;
  const spW = 350;
  ctx.strokeStyle = p.ghost;
  ctx.lineWidth = 2;
  ctx.strokeRect(spX, 26, spW, 396);
  ctx.fillStyle = p.label;
  ctx.font = `20px ${MONO}`;
  ctx.textAlign = 'left';
  ctx.fillText('TRANSDUCER', spX + 20, 54);

  const scx = spX + spW / 2;
  const scy = 232;
  const rms = waveRms(s.scope_wave);
  const beatPhase = ((t * bpm) / 60) % 1;
  const pump = 1 + (rms * 0.14 + Math.exp(-beatPhase * 7) * 0.08 * s.energy);

  // Corner mounting screws
  for (const [sx, sy] of [
    [spX + 34, 96],
    [spX + spW - 34, 96],
    [spX + 34, 388],
    [spX + spW - 34, 388],
  ]) {
    ctx.strokeStyle = p.dim;
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.arc(sx, sy, 8, 0, Math.PI * 2);
    ctx.stroke();
  }

  // Radiating sound wave arcs synced to beat + scope
  for (let i = 0; i < 4; i++) {
    const phase = (beatPhase + i * 0.25) % 1;
    const rr = 82 + phase * 76;
    ctx.strokeStyle = i % 2 === 0 ? p.accentB : p.main;
    ctx.globalAlpha = (1 - phase) * (0.25 + rms * 0.75);
    ctx.lineWidth = 2.5;
    ctx.beginPath();
    ctx.arc(scx, scy, rr, -0.7, 0.7);
    ctx.stroke();
    ctx.beginPath();
    ctx.arc(scx, scy, rr, Math.PI - 0.7, Math.PI + 0.7);
    ctx.stroke();
  }
  ctx.globalAlpha = 1;

  // Speaker frame + surround + pulsing cone + dust cap
  ctx.strokeStyle = p.dim;
  ctx.lineWidth = 4;
  ctx.beginPath();
  ctx.arc(scx, scy, 108, 0, Math.PI * 2);
  ctx.stroke();

  ctx.strokeStyle = p.main;
  ctx.lineWidth = 6;
  ctx.beginPath();
  ctx.arc(scx, scy, 92 * pump, 0, Math.PI * 2);
  ctx.stroke();

  ctx.fillStyle = p.ghost;
  ctx.beginPath();
  ctx.arc(scx, scy, 82 * pump, 0, Math.PI * 2);
  ctx.fill();

  ctx.strokeStyle = p.text;
  ctx.lineWidth = 3;
  ctx.beginPath();
  ctx.arc(scx, scy, 34 * (1 + (pump - 1) * 1.4), 0, Math.PI * 2);
  ctx.stroke();

  // ── Module 4: Station & World Telemetry (x: 1516..2020) ──
  const tx = 1516;
  const tw = SCREEN_W - tx - 28;
  ctx.textAlign = 'left';
  ctx.fillStyle = p.main;
  ctx.font = `700 84px ${DIGITS}`;
  ctx.fillText(s.frequency_mhz.toFixed(1), tx, 78);
  ctx.fillStyle = p.dim;
  ctx.font = `28px ${UI}`;
  ctx.fillText('MHz', tx + 320, 92);

  ctx.fillStyle = p.text;
  fitText(ctx, s.station_name, tw, 46, UI, '700');
  ctx.fillText(s.station_name, tx, 154);

  ctx.fillStyle = p.label;
  ctx.font = `24px ${UI}`;
  ctx.fillText(`${genreLabel(s.current_genre)}  ·  ${s.current_key.toUpperCase()}  ·  ${bpm} BPM`, tx, 200);

  // Energy & Static compact bars
  ctx.fillStyle = p.label;
  ctx.font = `20px ${MONO}`;
  ctx.fillText('ENERGY', tx, 246);
  hbar(ctx, p, tx + 96, 236, tw - 96, 18, s.energy, p.main);
  ctx.fillText('STATIC', tx, 280);
  hbar(ctx, p, tx + 96, 270, tw - 96, 18, s.radio_static, p.accentA);

  drawWorldBadges(ctx, w, p, tx, 340);
  ticker(f, tx, 404, tw, 24);
  staticSnow(f);
}

// ── 8. Topo Radar layout (Marching Squares + 8×8 Hatched Scan Matrix) ──────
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

  // 8x8 cell means for DAT scan grid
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

  // Marching Squares extraction across 7 elevation iso-levels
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

function topoRadarLayout(f: Frame) {
  const { ctx, s, t, p, w } = f;
  clear(ctx);

  // Terrain archetype & seed follow the tuned frequency band
  const seedBucket = Math.max(0, Math.round((s.frequency_mhz - FM_MIN) * 1.4));
  const terrain = getTopoTerrain(seedBucket);
  const rms = waveRms(s.scope_wave);
  const pulse = 1 + (s.energy * 0.08 + rms * 0.12) * Math.sin(t * 3.2);

  // ── Left-Center: Topographic Iso-Contour Radar (x: 28..1148, y: 24..424) ──
  const mx = 28;
  const my = 24;
  const mw = 1120;
  const mh = 400;

  ctx.strokeStyle = p.ghost;
  ctx.lineWidth = 2;
  ctx.strokeRect(mx, my, mw, mh);

  // Subtle coordinate graticule
  ctx.strokeStyle = p.ghost;
  ctx.lineWidth = 1;
  for (let gx = 1; gx < 8; gx++) {
    const x = mx + (mw * gx) / 8;
    ctx.beginPath();
    ctx.moveTo(x, my);
    ctx.lineTo(x, my + mh);
    ctx.stroke();
  }
  for (let gy = 1; gy < 4; gy++) {
    const y = my + (mh * gy) / 4;
    ctx.beginPath();
    ctx.moveTo(mx, y);
    ctx.lineTo(mx + mw, y);
    ctx.stroke();
  }

  // Draw Marching Squares iso-contour lines grouped by level
  ctx.save();
  ctx.beginPath();
  ctx.rect(mx + 2, my + 2, mw - 4, mh - 4);
  ctx.clip();

  const cx = mx + mw / 2;
  const cy = my + mh / 2;
  const sx = mw * 0.96 * pulse;
  const sy = mh * 0.94 * pulse;

  for (let li = 0; li < 7; li++) {
    ctx.beginPath();
    for (let k = 0; k < terrain.contours.length; k++) {
      const seg = terrain.contours[k];
      if (seg.levelIdx !== li) continue;
      ctx.moveTo(cx + seg.x1 * sx, cy + seg.z1 * sy);
      ctx.lineTo(cx + seg.x2 * sx, cy + seg.z2 * sy);
    }
    ctx.strokeStyle =
      li >= 5 ? p.accentA : li >= 3 ? p.main : li >= 1 ? p.dim : p.ghost;
    ctx.lineWidth = li >= 5 ? 2.4 : li >= 3 ? 1.8 : 1.2;
    ctx.stroke();
  }

  // Radar scanline sweep across the topo map
  const scanX = mx + ((t * 140) % mw);
  const grad = ctx.createLinearGradient(scanX - 90, 0, scanX, 0);
  grad.addColorStop(0, 'rgba(0,0,0,0)');
  grad.addColorStop(1, p.main);
  ctx.globalAlpha = 0.22 + rms * 0.25;
  ctx.fillStyle = grad;
  ctx.fillRect(scanX - 90, my, 90, mh);
  ctx.globalAlpha = 0.85;
  ctx.strokeStyle = p.main;
  ctx.lineWidth = 2;
  ctx.beginPath();
  ctx.moveTo(scanX, my);
  ctx.lineTo(scanX, my + mh);
  ctx.stroke();
  ctx.globalAlpha = 1;

  // POI peak markers & telemetry callouts
  ctx.textBaseline = 'middle';
  ctx.textAlign = 'left';
  for (const poi of terrain.pois) {
    const px = cx + poi.nx * sx;
    const py = cy + poi.nz * sy;
    const isPeak = poi.label === 'PEAK';
    ctx.strokeStyle = isPeak ? p.accentA : p.text;
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.arc(px, py, isPeak ? 10 : 6, 0, Math.PI * 2);
    ctx.stroke();
    ctx.beginPath();
    ctx.moveTo(px - 14, py);
    ctx.lineTo(px + 14, py);
    ctx.moveTo(px, py - 14);
    ctx.lineTo(px, py + 14);
    ctx.stroke();

    ctx.fillStyle = isPeak ? p.accentA : p.text;
    ctx.font = `${isPeak ? '700 20' : '18'}px ${MONO}`;
    const elev = Math.round(poi.elevation * (0.95 + s.energy * 0.12));
    ctx.fillText(`${poi.label} +${elev}m`, px + 16, py - 8);
  }
  ctx.restore();

  // Map corner header
  ctx.fillStyle = '#000';
  ctx.fillRect(mx + 12, my + 10, 420, 30);
  ctx.fillStyle = p.main;
  ctx.font = `20px ${MONO}`;
  ctx.textBaseline = 'middle';
  ctx.textAlign = 'left';
  ctx.fillText(`TOPO RADAR // SECTOR ${s.frequency_mhz.toFixed(1)} MHz`, mx + 18, my + 26);

  // ── Center-Right: 8×8 Tactical Hatched Scan Matrix (x: 1172..1544) ──
  const dx = 1172;
  const dy = 24;
  const dw = 372;
  const dh = 400;
  ctx.strokeStyle = p.ghost;
  ctx.lineWidth = 2;
  ctx.strokeRect(dx, dy, dw, dh);

  ctx.fillStyle = p.label;
  ctx.font = `20px ${MONO}`;
  ctx.fillText('DAT 8×8 SCAN MATRIX', dx + 16, dy + 24);

  const gridPad = 18;
  const gridTop = dy + 48;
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
        ctx.lineWidth = 1.5;
        ctx.strokeRect(rx, ry, rw, rh);
      } else if (val >= scanThreshold) {
        ctx.strokeStyle = p.main;
        ctx.lineWidth = 1.5;
        ctx.strokeRect(rx, ry, rw, rh);
        // Tactical diagonal hatching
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

  // ── Right Telemetry Panel (x: 1568..2020) ──
  const tx = 1568;
  const tw = SCREEN_W - tx - 28;
  ctx.textAlign = 'left';
  ctx.fillStyle = p.main;
  ctx.font = `700 80px ${DIGITS}`;
  ctx.fillText(s.frequency_mhz.toFixed(1), tx, 72);
  ctx.fillStyle = p.dim;
  ctx.font = `26px ${UI}`;
  ctx.fillText('MHz', tx + 306, 86);

  ctx.fillStyle = p.text;
  fitText(ctx, s.station_name, tw, 44, UI, '700');
  ctx.fillText(s.station_name, tx, 146);

  ctx.fillStyle = p.label;
  ctx.font = `24px ${UI}`;
  ctx.fillText(`${genreLabel(s.current_genre)}  ·  ${s.current_key.toUpperCase()}`, tx, 192);
  ctx.fillText(`${genreBpm(s)} BPM  ·  ${s.section_name}  ·  BAR ${s.bar_counter}`, tx, 228);

  ctx.fillStyle = p.label;
  ctx.font = `20px ${MONO}`;
  ctx.fillText('LOCK', tx, 274);
  hbar(ctx, p, tx + 72, 264, tw - 72, 18, s.signal_strength, p.main);

  drawWorldBadges(ctx, w, p, tx, 332);
  ticker(f, tx, 398, tw, 24);
  staticSnow(f);
}

// ── Layout registry & main draw entry ──────────────────────────────────────
type LayoutFn = (f: Frame) => void;

export const LAYOUTS: Record<LayoutName, LayoutFn> = {
  Classic: classic,
  Spectrum: spectrumLayout,
  'Tuning dial': dialLayout,
  Terminal: terminalLayout,
  'OP-1 Rig': op1RigLayout,
  'Topo Radar': topoRadarLayout,
  Minimal: minimalLayout,
  Phosphor: phosphorLayout,
};

let transportState: TransportState = { playing: true, recording: false };
export function setTransportState(t: TransportState) {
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

export function drawScreen(
  ctx: Ctx,
  s: RadioSnapshot,
  c: RadioControls,
  time: number,
  layout: LayoutName = 'Classic',
  palette: Palette = PALETTES['LCD green'],
  world: WorldState = DEFAULT_WORLD,
) {
  if (lastLayout.get(ctx) !== layout) {
    lastLayout.set(ctx, layout);
    clear(ctx);
  }
  const fn = LAYOUTS[layout] ?? LAYOUTS.Classic;
  fn({ ctx, s, c, t: time, p: palette, w: world });
  transportBadge(ctx, time, palette);
}
