import {
  drawHeroVisual,
  HERO_H,
  HERO_VISUAL_MODES,
  HERO_W,
  type HeroVisualMode,
} from './heroVisuals';
import {
  drawScreen,
  LAYOUT_NAMES,
  LIVE_GENRES,
  loadScreenFont,
  PALETTE_NAMES,
  PALETTES,
  radio,
  SCREEN_H,
  SCREEN_W,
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

/** Optional `@JavascriptInterface` injected by Android WebView (`apps/android`). */
interface NullfunkAndroidBridge {
  nativeGetSnapshot?: () => string;
  nativeGetWorldState?: () => string;
  getModelState?: () => string;
  getModelStatus?: () => string;
  pickModel?: () => void;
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
  'Ambient',
  'Classical',
  'Groove',
  'Club',
  'Synth',
  'Guitar',
  'Bass',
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

const canvas = document.getElementById('nf-screen') as HTMLCanvasElement;
canvas.width = SCREEN_W;
canvas.height = SCREEN_H;
const ctx = canvas.getContext('2d')!;

const heroCanvas = document.getElementById('nf-hero-canvas') as HTMLCanvasElement | null;
if (heroCanvas) {
  heroCanvas.width = HERO_W;
  heroCanvas.height = HERO_H;
}
const heroCtx = heroCanvas?.getContext('2d') ?? null;
const heroModeButtonsEl = document.getElementById('hero-mode-buttons') as HTMLElement | null;
const heroWrapEl = document.getElementById('hero-canvas-wrap') as HTMLElement | null;
let activeHeroMode: HeroVisualMode = 'chassis';
const heroModeButtons = new Map<HeroVisualMode, HTMLButtonElement>();

function setHeroMode(mode: HeroVisualMode) {
  activeHeroMode = mode;
  heroModeButtons.forEach((btn, id) => {
    btn.classList.toggle('active', id === mode);
  });
}

if (heroModeButtonsEl) {
  for (const m of HERO_VISUAL_MODES) {
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = `nf-btn${m.id === activeHeroMode ? ' active' : ''}`;
    btn.textContent = m.label;
    btn.addEventListener('click', () => setHeroMode(m.id));
    heroModeButtonsEl.appendChild(btn);
    heroModeButtons.set(m.id, btn);
  }
}

heroWrapEl?.addEventListener('click', () => {
  const idx = HERO_VISUAL_MODES.findIndex((m) => m.id === activeHeroMode);
  const next = HERO_VISUAL_MODES[(idx + 1) % HERO_VISUAL_MODES.length].id;
  setHeroMode(next);
});

const aiStripEl = document.getElementById('nf-ai-strip') as HTMLElement;
const aiPhaseEl = document.getElementById('nf-ai-phase') as HTMLElement;
const aiModelEl = document.getElementById('nf-ai-model') as HTMLElement;
const aiDetailEl = document.getElementById('nf-ai-detail') as HTMLElement;
const aiTimerEl = document.getElementById('nf-ai-timer') as HTMLElement;
const btnLoadGguf = document.getElementById('btn-load-gguf') as HTMLButtonElement;

const stationMetaEl = document.getElementById('active-station-meta') as HTMLElement;
const layoutButtonsEl = document.getElementById('layout-buttons') as HTMLElement;
const paletteSwatchesEl = document.getElementById('palette-swatches') as HTMLElement;
const familyBarEl = document.getElementById('family-bar') as HTMLElement;
const genreGridEl = document.getElementById('genre-grid') as HTMLElement;
const moodChipsEl = document.getElementById('mood-chips') as HTMLElement;

const btnPlay = document.getElementById('btn-play') as HTMLButtonElement;
const btnStop = document.getElementById('btn-stop') as HTMLButtonElement;
const btnRec = document.getElementById('btn-rec') as HTMLButtonElement;
const btnSeekPrev = document.getElementById('btn-seek-prev') as HTMLButtonElement;
const btnSeekNext = document.getElementById('btn-seek-next') as HTMLButtonElement;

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

let activeLayout: LayoutName = radio.getLayout();
let activePalette: PaletteName = radio.getPalette();
let activeFamily: 'All' | GenreFamily = 'All';

const android = typeof window !== 'undefined' ? window.NullfunkAndroid : undefined;

// ── Android WebView bridge wiring ──────────────────────────────────────────
function pollLegacyModelStatus() {
  if (!android?.getModelStatus) return;
  try {
    const raw = android.getModelStatus() ?? '';
    const upper = raw.toUpperCase();
    if (upper.includes('LOAD')) {
      radio.setModelActivity({
        phase: 'loading',
        backend: 'ON-DEVICE 0.8B',
        modelName: 'Qwen3.5-0.8B Q4_K_M',
        detail: raw,
      });
    } else if (upper.includes('THINK') || upper.includes('GEN')) {
      radio.setModelActivity({
        phase: 'thinking',
        backend: 'ON-DEVICE 0.8B',
        modelName: 'Qwen3.5-0.8B Q4_K_M',
        detail: raw,
      });
    } else if (upper.includes('0.8B') || upper.includes('READY')) {
      radio.setModelActivity({
        phase: 'ready',
        backend: 'ON-DEVICE 0.8B',
        modelName: 'Qwen3.5-0.8B Q4_K_M',
        detail: raw || 'On-device SLM ready',
      });
    } else if (raw) {
      radio.setModelActivity({
        phase: 'fallback',
        backend: 'OFFLINE BRAIN',
        modelName: 'radio-director',
        detail: raw,
      });
    }
  } catch {
    // Ignore transient bridge errors
  }
}

if (android) {
  if (typeof android.pickModel === 'function') {
    btnLoadGguf.classList.add('visible');
    btnLoadGguf.addEventListener('click', () => {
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

  // Poll native engine snapshot, WorldState, and ModelActivity at ~30 FPS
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

// ── Build Display Mode Buttons (5 real modes) ──────────────────────────────
const layoutButtons = new Map<LayoutName, HTMLButtonElement>();
for (const name of LAYOUT_NAMES) {
  const btn = document.createElement('button');
  btn.type = 'button';
  btn.className = `nf-btn${name === activeLayout ? ' active' : ''}`;
  btn.textContent = name;
  btn.addEventListener('click', () => setLayout(name));
  layoutButtons.set(name, btn);
  layoutButtonsEl.appendChild(btn);
}

// ── Build 6 Palette Swatches ───────────────────────────────────────────────
const paletteSwatches = new Map<PaletteName, HTMLButtonElement>();
for (const name of PALETTE_NAMES) {
  const btn = document.createElement('button');
  btn.type = 'button';
  btn.className = `nf-swatch-btn${name === activePalette ? ' active' : ''}`;
  btn.title = name;
  btn.setAttribute('aria-label', name);
  const dot = document.createElement('span');
  dot.className = 'dot';
  dot.style.background = PALETTES[name].main;
  btn.appendChild(dot);
  btn.addEventListener('click', () => setPalette(name));
  paletteSwatches.set(name, btn);
  paletteSwatchesEl.appendChild(btn);
}

// ── Build Genre Family Filter + 28-Genre Grid ──────────────────────────────
const familyButtons = new Map<'All' | GenreFamily, HTMLButtonElement>();
for (const fam of FAMILIES) {
  const btn = document.createElement('button');
  btn.type = 'button';
  btn.className = `nf-family-btn${fam === activeFamily ? ' active' : ''}`;
  btn.textContent = fam.toUpperCase();
  btn.addEventListener('click', () => setFamilyFilter(fam));
  familyButtons.set(fam, btn);
  familyBarEl.appendChild(btn);
}

const genreButtons = new Map<string, { btn: HTMLButtonElement; family: GenreFamily }>();
for (const g of LIVE_GENRES) {
  const btn = document.createElement('button');
  btn.type = 'button';
  btn.className = 'nf-genre-pill';
  const metaSpan = document.createElement('span');
  metaSpan.className = 'meta';
  metaSpan.textContent = `${g.frequencyMhz.toFixed(1)} MHz · ${g.defaultBpm} BPM`;
  const nameSpan = document.createElement('span');
  nameSpan.className = 'name';
  nameSpan.textContent = g.displayName;
  btn.append(metaSpan, nameSpan);
  btn.addEventListener('click', () => {
    radio.selectGenre(g.slug);
    syncControls();
  });
  genreButtons.set(g.slug, { btn, family: g.family });
  genreGridEl.appendChild(btn);
}

// ── Build Mood Chips ───────────────────────────────────────────────────────
let mockPromptTimer: number | undefined;
function submitFieldLog(text: string) {
  const clean = text.trim();
  if (!clean) return;
  radio.directPrompt(clean);

  // In standalone mock preview (no Android bridge), demonstrate live thinking state
  if (!android) {
    if (mockPromptTimer !== undefined) window.clearTimeout(mockPromptTimer);
    const startedAtMs = Date.now();
    radio.setModelActivity({
      phase: 'thinking',
      backend: 'LOCAL 0.8B',
      modelName: 'Qwen3.5-0.8B Q4_K_M',
      detail: `Thinking: "${clean}"…`,
      startedAtMs,
    });
    mockPromptTimer = window.setTimeout(() => {
      radio.setModelActivity({
        phase: 'ready',
        backend: 'LOCAL 0.8B',
        modelName: 'Qwen3.5-0.8B Q4_K_M',
        detail: `Directive applied for "${clean}"`,
        lastLatencyMs: Date.now() - startedAtMs,
      });
    }, 1400);
  }
}

for (const chip of MOOD_CHIPS) {
  const btn = document.createElement('button');
  btn.type = 'button';
  btn.className = 'nf-chip';
  btn.textContent = chip;
  btn.addEventListener('click', () => {
    promptInput.value = chip;
    submitFieldLog(chip);
  });
  moodChipsEl.appendChild(btn);
}

// ── UI State Helpers ───────────────────────────────────────────────────────
function setLayout(name: LayoutName) {
  activeLayout = name;
  radio.setLayout(name);
  layoutButtons.forEach((btn, k) => btn.classList.toggle('active', k === name));
}

function setPalette(name: PaletteName) {
  activePalette = name;
  radio.setPalette(name);
  paletteSwatches.forEach((btn, k) => btn.classList.toggle('active', k === name));
  const p = PALETTES[name];
  document.documentElement.style.setProperty('--accent', p.main);
  document.documentElement.style.setProperty('--accent-soft', `${p.main}24`);
}

function setFamilyFilter(fam: 'All' | GenreFamily) {
  activeFamily = fam;
  familyButtons.forEach((btn, k) => btn.classList.toggle('active', k === fam));
  genreButtons.forEach(({ btn, family }) => {
    btn.classList.toggle('hidden', fam !== 'All' && family !== fam);
  });
}

btnPlay.addEventListener('click', () => {
  radio.transportAction('play');
  syncControls();
});
btnStop.addEventListener('click', () => {
  radio.transportAction('stop');
  syncControls();
});
btnRec.addEventListener('click', () => {
  radio.transportAction('rec');
  syncControls();
});
btnSeekPrev.addEventListener('click', () => {
  radio.seek(-1);
  syncControls();
});
btnSeekNext.addEventListener('click', () => {
  radio.seek(1);
  syncControls();
});

RACK_MACROS.forEach((macro) => {
  const { input, val } = sliders[macro];
  input.addEventListener('input', () => {
    const v = parseFloat(input.value);
    val.textContent = `${Math.round(v * 100)}%`;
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

function syncAiStrip() {
  const m = radio.modelActivity;
  const active = ACTIVE_PHASES.has(m.phase);
  aiStripEl.classList.toggle('active', active);
  aiStripEl.classList.toggle('fallback', m.phase === 'fallback');
  aiStripEl.classList.toggle('error', m.phase === 'error');

  if (m.phase === 'loading') aiPhaseEl.textContent = 'LOADING 0.8B';
  else if (m.phase === 'thinking') aiPhaseEl.textContent = 'AI THINKING';
  else if (m.phase === 'generating') aiPhaseEl.textContent = 'GENERATING';
  else if (m.phase === 'applying') aiPhaseEl.textContent = 'APPLYING';
  else if (m.phase === 'fallback') aiPhaseEl.textContent = 'OFFLINE BRAIN';
  else if (m.phase === 'error') aiPhaseEl.textContent = 'AI ERROR';
  else aiPhaseEl.textContent = m.backend.toUpperCase() || 'READY';

  aiModelEl.textContent = m.modelName;
  aiDetailEl.textContent = m.detail || 'Standby';

  if (active && m.startedAtMs) {
    aiTimerEl.textContent = `${Math.max(0, (Date.now() - m.startedAtMs) / 1000).toFixed(1)}s`;
  } else if (typeof m.lastLatencyMs === 'number') {
    aiTimerEl.textContent = `${(m.lastLatencyMs / 1000).toFixed(1)}s`;
  } else {
    aiTimerEl.textContent = '';
  }
}

function normalizeCutoff(v?: number): number {
  if (typeof v !== 'number' || !Number.isFinite(v)) return 0.68;
  if (v <= 1) return Math.max(0, Math.min(1, v));
  // Convert Hz (80..18000) to normalized 0..1 log scale
  return Math.max(0, Math.min(1, Math.log(v / 80) / Math.log(18000 / 80)));
}

function syncSlider(macro: RackMacro, value: number) {
  const { input, val } = sliders[macro];
  if (document.activeElement !== input) {
    const v = Math.max(0, Math.min(1, value));
    input.value = String(v);
    val.textContent = `${Math.round(v * 100)}%`;
  }
}

function syncControls() {
  const s = radio.snapshot;
  const t = radio.transport;
  setTransportState(t);

  btnPlay.classList.toggle('active', t.playing);
  btnStop.classList.toggle('active', !t.playing);
  btnRec.classList.toggle('active', t.recording);

  stationMetaEl.textContent = `${s.frequency_mhz.toFixed(1)} MHz · ${s.current_genre.replace(/-/g, ' ').toUpperCase()}`;

  genreButtons.forEach(({ btn }, slug) => {
    btn.classList.toggle('active', slug === s.current_genre);
  });

  syncSlider('energy', s.energy);
  syncSlider('radio_static', s.radio_static);
  syncSlider('tape_wear', s.tape_wear);
  syncSlider('rain', s.ambience);
  syncSlider('reverb', s.reverb_mix ?? s.space_macro);
  syncSlider('delay', s.delay_mix ?? 0.32);
  syncSlider('cutoff', normalizeCutoff(s.filter_cutoff));

  syncAiStrip();
}

radio.subscribe(syncControls);
setPalette(activePalette);
syncControls();

// ── Render loop ────────────────────────────────────────────────────────────
void loadScreenFont();

let lastMs = performance.now();
function loop(nowMs: number) {
  const dt = Math.min(0.1, (nowMs - lastMs) / 1000);
  lastMs = nowMs;
  radio.tick(dt);
  setTransportState(radio.transport);

  // Keep elapsed timer live on the HTML AI strip when active
  if (ACTIVE_PHASES.has(radio.modelActivity.phase) && radio.modelActivity.startedAtMs) {
    aiTimerEl.textContent = `${Math.max(0, (Date.now() - radio.modelActivity.startedAtMs) / 1000).toFixed(1)}s`;
  }

  if (heroCtx) {
    drawHeroVisual(
      heroCtx,
      activeHeroMode,
      radio.snapshot,
      radio.transport.playing,
      nowMs / 1000,
      PALETTES[activePalette],
      radio.modelActivity,
    );
  }

  drawScreen(
    ctx,
    radio.snapshot,
    radio.controls,
    nowMs / 1000,
    activeLayout,
    PALETTES[activePalette],
    radio.world,
    radio.modelActivity,
  );
  requestAnimationFrame(loop);
}
requestAnimationFrame(loop);
