import {
  drawScreen32,
  GENRE_BPM,
  LAYOUT_NAMES,
  LIVE_GENRES,
  loadScreenFont,
  MINIMAL_LAYOUT_NAMES,
  PALETTE_NAMES,
  PALETTES,
  radio,
  SCREEN32_H,
  SCREEN32_W,
  setTransportState,
  type GenreFamily,
  type LayoutName,
  type MacroName,
  type ModelActivity,
  type ModelPhase,
  type PaletteName,
  type RadioSnapshot,
  type WorldState,
} from './index';
import { MINIMAL_LAYOUTS } from './minimal';

/** Optional `@JavascriptInterface` injected by Android WebView (`apps/android`). */
interface NullfunkAndroidBridge {
  nativeGetSnapshot?: () => string;
  nativeGetWorldState?: () => string;
  getModelState?: () => string;
  getModelStatus?: () => string;
  pickModel?: () => void;
  isPlaying?: () => boolean;
  setPlaying?: (playing: boolean) => void;
  setRecording?: (recording: boolean) => void;
  setMacro?: (name: string, value: number) => void;
  setGenre?: (slug: string) => void;
  tuneFrequency?: (mhz: number) => void;
  directPrompt?: (prompt: string) => void;
}

declare global {
  interface Window {
    NullfunkAndroid?: NullfunkAndroidBridge;
  }
}

const MOOD_CHIPS = ['salty green', 'spicy berlin', '3 AM ash rain', 'velvet rust'] as const;
const FAMILIES: ReadonlyArray<'All' | GenreFamily> = [
  'All',
  'Club',
  'Groove',
  'Ambient',
  'Bass',
  'Synth',
  'Guitar',
  'Classical',
];

type RackMacro = 'energy' | 'radio_static' | 'tape_wear' | 'rain' | 'reverb' | 'delay' | 'cutoff';
const RACK_MACROS: readonly RackMacro[] = [
  'energy',
  'radio_static',
  'tape_wear',
  'rain',
  'reverb',
  'delay',
  'cutoff',
];

const ACTIVE_PHASES = new Set<ModelPhase>(['loading', 'thinking', 'generating', 'applying']);
const isMinimalLayout = (name: LayoutName): name is keyof typeof MINIMAL_LAYOUTS =>
  name in MINIMAL_LAYOUTS;

const canvas = document.getElementById('nf-screen') as HTMLCanvasElement;
const ctx = canvas.getContext('2d')!;
const legacyOffscreen = document.createElement('canvas');
legacyOffscreen.width = SCREEN32_W;
legacyOffscreen.height = SCREEN32_H;
const legacyCtx = legacyOffscreen.getContext('2d')!;

const hudStationEl = document.getElementById('hud-station') as HTMLElement;
const hudModesEl = document.getElementById('hud-modes') as HTMLElement;
const modelPillEl = document.getElementById('nf-model-pill') as HTMLButtonElement;
const aiPhaseEl = document.getElementById('nf-ai-phase') as HTMLElement;
const aiTimerEl = document.getElementById('nf-ai-timer') as HTMLElement;

const btnPlay = document.getElementById('btn-play') as HTMLButtonElement;
const btnRec = document.getElementById('btn-rec') as HTMLButtonElement;
const btnSynth = document.getElementById('btn-synth') as HTMLButtonElement;
const btnSynthClose = document.getElementById('btn-synth-close') as HTMLButtonElement;
const synthBackdrop = document.getElementById('synth-backdrop') as HTMLElement;
const synthOverlay = document.getElementById('synth-overlay') as HTMLElement;

const hudPrev = document.getElementById('hud-prev') as HTMLButtonElement;
const hudNext = document.getElementById('hud-next') as HTMLButtonElement;
const sheetPrev = document.getElementById('sheet-prev') as HTMLButtonElement;
const sheetNext = document.getElementById('sheet-next') as HTMLButtonElement;

const stationFreqEl = document.getElementById('station-freq') as HTMLElement;
const stationSubEl = document.getElementById('station-sub') as HTMLElement;
const layoutButtonsEl = document.getElementById('layout-buttons') as HTMLElement;
const paletteSwatchesEl = document.getElementById('palette-swatches') as HTMLElement;
const familyBarEl = document.getElementById('family-bar') as HTMLElement;
const genreGridEl = document.getElementById('genre-grid') as HTMLElement;
const moodChipsEl = document.getElementById('mood-chips') as HTMLElement;

const promptForm = document.getElementById('prompt-form') as HTMLFormElement;
const promptInput = document.getElementById('prompt-input') as HTMLInputElement;

const sliders = Object.fromEntries(
  RACK_MACROS.map((name) => [
    name,
    {
      input: document.getElementById(`slider-${name}`) as HTMLInputElement,
      val: document.getElementById(`val-${name}`) as HTMLElement,
    },
  ]),
) as Record<RackMacro, { input: HTMLInputElement; val: HTMLElement }>;

// Default to the updated Mono Deck + Signal palette from main
let activeLayout: LayoutName = 'Mono Deck';
let activePalette: PaletteName = 'Signal';
let activeFamily: 'All' | GenreFamily = 'All';
let synthOpen = false;

const android = typeof window !== 'undefined' ? window.NullfunkAndroid : undefined;

// ── Responsive Full-Bleed Landscape Canvas Sizing ──────────────────────────
function resizeCanvas() {
  const dpr = Math.min(window.devicePixelRatio || 1, 2);
  const w = Math.max(320, Math.round(window.innerWidth * dpr));
  const h = Math.max(200, Math.round(window.innerHeight * dpr));
  if (canvas.width !== w || canvas.height !== h) {
    canvas.width = w;
    canvas.height = h;
  }
}
resizeCanvas();
window.addEventListener('resize', resizeCanvas);

// ── Synth Sheet Toggle ─────────────────────────────────────────────────────
function setSynthOpen(open: boolean) {
  synthOpen = open;
  synthOverlay.classList.toggle('open', open);
  synthBackdrop.classList.toggle('open', open);
  synthOverlay.inert = !open;
  synthOverlay.setAttribute('aria-hidden', String(!open));
  btnSynth.setAttribute('aria-expanded', String(open));
}

btnSynth.addEventListener('click', () => setSynthOpen(!synthOpen));
btnSynthClose.addEventListener('click', () => setSynthOpen(false));
synthBackdrop.addEventListener('click', () => setSynthOpen(false));

// ── Android WebView bridge wiring ──────────────────────────────────────────
function pollLegacyModelStatus() {
  if (!android?.getModelStatus) return;
  try {
    const raw = android.getModelStatus() ?? '';
    const upper = raw.toUpperCase();
    if (upper.includes('LOAD')) {
      radio.setModelActivity({
        phase: 'loading',
        backend: 'ON-DEVICE',
        modelName: 'Qwen3-0.6B v3 Q4',
        detail: raw,
      });
    } else if (upper.includes('THINK') || upper.includes('GEN')) {
      radio.setModelActivity({
        phase: 'thinking',
        backend: 'ON-DEVICE',
        modelName: 'Qwen3-0.6B v3 Q4',
        detail: raw,
      });
    } else if (upper.includes('0.6B') || upper.includes('0.8B') || upper.includes('READY')) {
      radio.setModelActivity({
        phase: 'ready',
        backend: 'ON-DEVICE',
        modelName: 'Qwen3-0.6B v3 Q4',
        detail: raw || 'On-device SLM ready',
      });
    } else if (raw) {
      radio.setModelActivity({
        phase: 'fallback',
        backend: 'OFFLINE',
        modelName: 'radio-director',
        detail: raw,
      });
    }
  } catch {
    // Ignore transient bridge errors
  }
}

if (android) {
  if (typeof android.isPlaying === 'function') {
    try {
      setTransportState({ ...radio.transport, playing: Boolean(android.isPlaying()) });
    } catch {
      // Ignore bridge errors
    }
  }

  if (typeof android.pickModel === 'function') {
    modelPillEl.title = 'Tap to load local .gguf model';
    modelPillEl.addEventListener('click', () => {
      try {
        android.pickModel?.();
      } catch {
        // Ignore bridge errors
      }
    });
  }

  radio.onCommand = (cmd) => {
    try {
      if (cmd.type === 'transport') {
        if (cmd.action === 'play') android.setPlaying?.(true);
        if (cmd.action === 'stop') android.setPlaying?.(false);
        if (cmd.action === 'rec') android.setRecording?.(cmd.recording);
      } else if (cmd.type === 'macro') {
        android.setMacro?.(cmd.name, cmd.value);
      } else if (cmd.type === 'select_genre') {
        android.setGenre?.(cmd.genre);
      } else if (cmd.type === 'tune') {
        android.tuneFrequency?.(cmd.frequency_mhz);
      } else if (cmd.type === 'direct_prompt') {
        android.directPrompt?.(cmd.prompt);
      }
    } catch {
      // Ignore bridge errors so UI remains responsive
    }
  };

  window.setInterval(() => {
    try {
      const snapJson = android.nativeGetSnapshot?.();
      if (snapJson) {
        const parsed = JSON.parse(snapJson) as RadioSnapshot;
        if (parsed && typeof parsed.frequency_mhz === 'number') {
          radio.setSnapshot(parsed);
        }
      }
      const worldJson = android.nativeGetWorldState?.();
      if (worldJson) {
        const w = JSON.parse(worldJson) as Partial<WorldState> & { day_count?: number };
        if (w) radio.setWorldState(w);
      }
      if (typeof android.isPlaying === 'function') {
        const nativePlaying = Boolean(android.isPlaying());
        if (radio.transport.playing !== nativePlaying) {
          setTransportState({ ...radio.transport, playing: nativePlaying });
          syncControls();
        }
      }
      if (typeof android.getModelState === 'function') {
        const modelJson = android.getModelState();
        if (modelJson) {
          const parsedModel = JSON.parse(modelJson) as Partial<ModelActivity>;
          if (parsedModel && typeof parsedModel.phase === 'string') {
            radio.setModelActivity(parsedModel);
          }
        }
      }
    } catch {
      // Ignore transient parse errors
    }
  }, 33);

  if (typeof android.getModelState !== 'function') {
    pollLegacyModelStatus();
    window.setInterval(pollLegacyModelStatus, 1500);
  }
}

// ── Tap canvas to cycle minimal layouts ────────────────────────────────────
canvas.addEventListener('click', () => {
  const idx = MINIMAL_LAYOUT_NAMES.indexOf(activeLayout as (typeof MINIMAL_LAYOUT_NAMES)[number]);
  const next = MINIMAL_LAYOUT_NAMES[(idx + 1) % MINIMAL_LAYOUT_NAMES.length];
  setLayout(next);
});

// ── Bottom HUD minimal mode bar ────────────────────────────────────────────
const hudModeButtons = new Map<LayoutName, HTMLButtonElement>();
for (const name of MINIMAL_LAYOUT_NAMES) {
  const btn = document.createElement('button');
  btn.type = 'button';
  btn.className = `hud-mode-btn${name === activeLayout ? ' active' : ''}`;
  btn.textContent = name.replace(/^Mono\s+/i, '');
  btn.addEventListener('click', () => setLayout(name));
  hudModeButtons.set(name, btn);
  hudModesEl.appendChild(btn);
}

// ── Synth Sheet Mode Buttons (minimal + legacy) ────────────────────────────
const layoutButtons = new Map<LayoutName, HTMLButtonElement>();
for (const name of LAYOUT_NAMES) {
  const btn = document.createElement('button');
  btn.type = 'button';
  btn.className = name === activeLayout ? 'on' : '';
  btn.textContent = name;
  btn.addEventListener('click', () => setLayout(name));
  layoutButtons.set(name, btn);
  layoutButtonsEl.appendChild(btn);
}

// ── Chamfered Accent Swatches ──────────────────────────────────────────────
const paletteSwatches = new Map<PaletteName, HTMLButtonElement>();
for (const name of PALETTE_NAMES) {
  const btn = document.createElement('button');
  btn.type = 'button';
  btn.className = `swatch-btn${name === activePalette ? ' on' : ''}`;
  btn.title = name;
  btn.setAttribute('aria-label', name);
  btn.style.background = PALETTES[name].main;
  btn.addEventListener('click', () => setPalette(name));
  paletteSwatches.set(name, btn);
  paletteSwatchesEl.appendChild(btn);
}

// ── Genre Family Filter + Chamfered Genre Pills ────────────────────────────
const familyButtons = new Map<'All' | GenreFamily, HTMLButtonElement>();
for (const fam of FAMILIES) {
  const btn = document.createElement('button');
  btn.type = 'button';
  btn.className = fam === activeFamily ? 'on' : '';
  btn.textContent = fam;
  btn.addEventListener('click', () => setFamilyFilter(fam));
  familyButtons.set(fam, btn);
  familyBarEl.appendChild(btn);
}

const genreButtons = new Map<string, { btn: HTMLButtonElement; family: GenreFamily }>();
for (const g of LIVE_GENRES) {
  const btn = document.createElement('button');
  btn.type = 'button';
  btn.className = 'cut-btn genre-btn';
  btn.textContent = g.displayName;
  btn.addEventListener('click', () => {
    radio.selectGenre(g.slug);
    syncControls();
  });
  genreButtons.set(g.slug, { btn, family: g.family });
  genreGridEl.appendChild(btn);
}

// ── Mood Chips + Prompt Submission ─────────────────────────────────────────
let mockPromptTimer: number | undefined;
function submitFieldLog(text: string) {
  const clean = text.trim();
  if (!clean) return;
  radio.directPrompt(clean);

  if (!android) {
    if (mockPromptTimer !== undefined) window.clearTimeout(mockPromptTimer);
    const startedAtMs = Date.now();
    radio.setModelActivity({
      phase: 'thinking',
      backend: 'LOCAL 0.6B',
      modelName: 'Qwen3-0.6B v3 Q4_K_M',
      detail: `Thinking: "${clean}"…`,
      startedAtMs,
    });
    mockPromptTimer = window.setTimeout(() => {
      radio.setModelActivity({
        phase: 'ready',
        backend: 'LOCAL 0.6B',
        modelName: 'Qwen3-0.6B v3 Q4_K_M',
        detail: `Directive applied for "${clean}"`,
        lastLatencyMs: Date.now() - startedAtMs,
      });
    }, 1400);
  }
}

for (const chip of MOOD_CHIPS) {
  const btn = document.createElement('button');
  btn.type = 'button';
  btn.className = 'mood-chip';
  btn.textContent = chip;
  btn.addEventListener('click', () => {
    promptInput.value = chip;
    submitFieldLog(chip);
    setSynthOpen(false);
  });
  moodChipsEl.appendChild(btn);
}

// ── UI State Helpers ───────────────────────────────────────────────────────
function setLayout(name: LayoutName) {
  activeLayout = name;
  radio.setLayout(name);
  hudModeButtons.forEach((btn, k) => btn.classList.toggle('active', k === name));
  layoutButtons.forEach((btn, k) => btn.classList.toggle('on', k === name));
}

function setPalette(name: PaletteName) {
  activePalette = name;
  radio.setPalette(name);
  paletteSwatches.forEach((btn, k) => btn.classList.toggle('on', k === name));
  document.documentElement.style.setProperty('--signal', PALETTES[name].accentA);
}

function setFamilyFilter(fam: 'All' | GenreFamily) {
  activeFamily = fam;
  familyButtons.forEach((btn, k) => btn.classList.toggle('on', k === fam));
  genreButtons.forEach(({ btn, family }) => {
    btn.classList.toggle('hidden', fam !== 'All' && family !== fam);
  });
}

btnPlay.addEventListener('click', () => {
  radio.transportAction(radio.transport.playing ? 'stop' : 'play');
  syncControls();
});
btnRec.addEventListener('click', () => {
  radio.transportAction('rec');
  syncControls();
});

const seekPrev = () => {
  radio.seek(-1);
  syncControls();
};
const seekNext = () => {
  radio.seek(1);
  syncControls();
};
hudPrev.addEventListener('click', seekPrev);
hudNext.addEventListener('click', seekNext);
sheetPrev.addEventListener('click', seekPrev);
sheetNext.addEventListener('click', seekNext);

function formatMacroValue(macro: RackMacro, v: number): string {
  if (macro === 'cutoff') {
    const hz = Math.round(120 * Math.pow(150, v));
    return hz >= 1000 ? `${(hz / 1000).toFixed(1)}k` : `${hz}`;
  }
  return `${Math.round(v * 100)}`;
}

RACK_MACROS.forEach((macro) => {
  const { input, val } = sliders[macro];
  input.addEventListener('input', () => {
    const v = parseFloat(input.value);
    val.textContent = formatMacroValue(macro, v);
    radio.setMacro(macro as MacroName, v);
  });
});

promptForm.addEventListener('submit', (e) => {
  e.preventDefault();
  const text = promptInput.value.trim();
  if (!text) return;
  submitFieldLog(text);
  promptInput.value = '';
});

function syncModelPill() {
  const m = radio.modelActivity;
  const active = ACTIVE_PHASES.has(m.phase);
  modelPillEl.classList.toggle('active', active);
  modelPillEl.classList.toggle('fallback', m.phase === 'fallback');
  modelPillEl.classList.toggle('error', m.phase === 'error');

  if (m.phase === 'loading') aiPhaseEl.textContent = 'LOADING';
  else if (m.phase === 'thinking') aiPhaseEl.textContent = 'THINKING';
  else if (m.phase === 'generating') aiPhaseEl.textContent = 'GENERATING';
  else if (m.phase === 'applying') aiPhaseEl.textContent = 'APPLYING';
  else if (m.phase === 'fallback') aiPhaseEl.textContent = 'OFFLINE';
  else if (m.phase === 'error') aiPhaseEl.textContent = 'ERROR';
  else aiPhaseEl.textContent = (m.backend || 'LOCAL 0.6B').toUpperCase();

  modelPillEl.title = `${m.modelName} — ${m.detail}`;

  if (active && m.startedAtMs) {
    aiTimerEl.textContent = `${Math.max(0, (Date.now() - m.startedAtMs) / 1000).toFixed(1)}s`;
  } else if (typeof m.lastLatencyMs === 'number') {
    aiTimerEl.textContent =
      m.lastLatencyMs < 1000
        ? `${Math.round(m.lastLatencyMs)}ms`
        : `${(m.lastLatencyMs / 1000).toFixed(1)}s`;
  } else {
    aiTimerEl.textContent = '';
  }
}

function normalizeCutoff(v?: number): number {
  if (typeof v !== 'number' || !Number.isFinite(v)) return 0.68;
  if (v <= 1) return Math.max(0, Math.min(1, v));
  return Math.max(0, Math.min(1, Math.log(v / 80) / Math.log(18000 / 80)));
}

function syncSlider(macro: RackMacro, value: number) {
  const { input, val } = sliders[macro];
  if (document.activeElement !== input) {
    const v = Math.max(0, Math.min(1, value));
    input.value = String(v);
    val.textContent = formatMacroValue(macro, v);
  }
}

function syncControls() {
  const s = radio.snapshot;
  const t = radio.transport;
  setTransportState(t);

  btnPlay.classList.toggle('on', t.playing);
  btnPlay.textContent = t.playing ? '❚❚' : '▶';
  btnRec.classList.toggle('on', t.recording);

  const bpm = Math.round(s.bpm ?? GENRE_BPM[s.current_genre] ?? 124);
  const key = (s.current_key || 'F MINOR').toUpperCase();
  hudStationEl.textContent = `${s.frequency_mhz.toFixed(1)} · ${s.station_name}`;
  stationFreqEl.textContent = s.frequency_mhz.toFixed(1);
  stationSubEl.textContent = `${s.station_name} · ${bpm} · ${key}`;

  genreButtons.forEach(({ btn }, slug) => {
    btn.classList.toggle('on', slug === s.current_genre);
  });

  syncSlider('energy', s.energy);
  syncSlider('radio_static', s.radio_static);
  syncSlider('tape_wear', s.tape_wear);
  syncSlider('rain', s.ambience);
  syncSlider('reverb', s.reverb_mix ?? s.space_macro);
  syncSlider('delay', s.delay_mix ?? 0.32);
  syncSlider('cutoff', normalizeCutoff(s.filter_cutoff));

  syncModelPill();
}

radio.subscribe(syncControls);
setPalette(activePalette);
setLayout(activeLayout);
syncControls();

// ── Render loop (native full-bleed landscape for minimal layouts) ──────────
void loadScreenFont();

let lastMs = performance.now();
function loop(nowMs: number) {
  const dt = Math.min(0.1, (nowMs - lastMs) / 1000);
  lastMs = nowMs;
  radio.tick(dt);
  setTransportState(radio.transport);

  if (ACTIVE_PHASES.has(radio.modelActivity.phase) && radio.modelActivity.startedAtMs) {
    aiTimerEl.textContent = `${Math.max(0, (Date.now() - radio.modelActivity.startedAtMs) / 1000).toFixed(1)}s`;
  }

  const palette = PALETTES[activePalette];
  const w = canvas.width;
  const h = canvas.height;
  const time = nowMs / 1000;

  if (isMinimalLayout(activeLayout)) {
    // Give the minimal visualizer comfortable safe-zone padding from the floating top/bottom HUD
    ctx.fillStyle = '#050607';
    ctx.fillRect(0, 0, w, h);
    const padTop = Math.round(h * 0.11);
    const padBot = Math.round(h * 0.11);
    const padX = Math.round(w * 0.03);
    ctx.save();
    ctx.translate(padX, padTop);
    MINIMAL_LAYOUTS[activeLayout]({
      ctx,
      s: radio.snapshot,
      c: radio.controls,
      t: time,
      accent: palette.accentA,
      w: w - padX * 2,
      h: h - padTop - padBot,
    });
    ctx.restore();
  } else {
    drawScreen32(
      legacyCtx,
      radio.snapshot,
      radio.controls,
      time,
      activeLayout,
      palette,
      radio.world,
      radio.modelActivity,
    );
    ctx.fillStyle = '#050607';
    ctx.fillRect(0, 0, w, h);
    const availH = h * 0.78;
    const availW = w * 0.94;
    const scale = Math.min(availW / SCREEN32_W, availH / SCREEN32_H);
    const dw = SCREEN32_W * scale;
    const dh = SCREEN32_H * scale;
    ctx.drawImage(legacyOffscreen, (w - dw) / 2, (h - dh) / 2, dw, dh);
  }

  requestAnimationFrame(loop);
}
requestAnimationFrame(loop);
