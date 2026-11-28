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
  type LayoutName,
  type MacroName,
  type PaletteName,
  type RadioSnapshot,
  type WorldState,
} from './index';

/** Optional `@JavascriptInterface` injected by Android WebView (`apps/android`). */
interface NullfunkAndroidBridge {
  nativeGetSnapshot?: () => string;
  nativeGetWorldState?: () => string;
  getModelStatus?: () => string;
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

const canvas = document.getElementById('nf-screen') as HTMLCanvasElement;
canvas.width = SCREEN_W;
canvas.height = SCREEN_H;
const ctx = canvas.getContext('2d')!;

const modelStatusEl = document.getElementById('nf-model-status') as HTMLElement;
const stationMetaEl = document.getElementById('active-station-meta') as HTMLElement;
const layoutButtonsEl = document.getElementById('layout-buttons') as HTMLElement;
const paletteButtonsEl = document.getElementById('palette-buttons') as HTMLElement;
const genreStripEl = document.getElementById('genre-strip') as HTMLElement;
const moodChipsEl = document.getElementById('mood-chips') as HTMLElement;

const btnCycleLayout = document.getElementById('btn-cycle-layout') as HTMLButtonElement;
const btnCyclePalette = document.getElementById('btn-cycle-palette') as HTMLButtonElement;
const btnPlay = document.getElementById('btn-play') as HTMLButtonElement;
const btnStop = document.getElementById('btn-stop') as HTMLButtonElement;
const btnRec = document.getElementById('btn-rec') as HTMLButtonElement;
const btnSeekPrev = document.getElementById('btn-seek-prev') as HTMLButtonElement;
const btnSeekNext = document.getElementById('btn-seek-next') as HTMLButtonElement;

const promptForm = document.getElementById('prompt-form') as HTMLFormElement;
const promptInput = document.getElementById('prompt-input') as HTMLInputElement;

const sliders: Record<'energy' | 'static' | 'tape' | 'rain', { input: HTMLInputElement; val: HTMLElement }> = {
  energy: {
    input: document.getElementById('slider-energy') as HTMLInputElement,
    val: document.getElementById('val-energy') as HTMLElement,
  },
  static: {
    input: document.getElementById('slider-static') as HTMLInputElement,
    val: document.getElementById('val-static') as HTMLElement,
  },
  tape: {
    input: document.getElementById('slider-tape') as HTMLInputElement,
    val: document.getElementById('val-tape') as HTMLElement,
  },
  rain: {
    input: document.getElementById('slider-rain') as HTMLInputElement,
    val: document.getElementById('val-rain') as HTMLElement,
  },
};

let activeLayout: LayoutName = 'Classic';
let activePalette: PaletteName = 'LCD green';

const android = typeof window !== 'undefined' ? window.NullfunkAndroid : undefined;

// ── Android WebView bridge wiring ──────────────────────────────────────────
function refreshModelStatus() {
  if (!android) {
    modelStatusEl.textContent = 'MOCK PREVIEW';
    modelStatusEl.classList.remove('fallback');
    return;
  }
  try {
    const raw = android.getModelStatus?.() ?? '';
    if (raw.toUpperCase().includes('0.8B') || raw.toUpperCase().includes('READY')) {
      modelStatusEl.textContent = raw.toUpperCase();
      modelStatusEl.classList.remove('fallback');
    } else if (raw) {
      modelStatusEl.textContent = raw.toUpperCase();
      modelStatusEl.classList.add('fallback');
    } else {
      modelStatusEl.textContent = 'OFFLINE FALLBACK';
      modelStatusEl.classList.add('fallback');
    }
  } catch {
    modelStatusEl.textContent = 'OFFLINE FALLBACK';
    modelStatusEl.classList.add('fallback');
  }
}

if (android) {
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

  // Poll native engine snapshot at ~30 FPS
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
    } catch {
      // Ignore transient parse errors
    }
  }, 33);

  refreshModelStatus();
  window.setInterval(refreshModelStatus, 3000);
} else {
  refreshModelStatus();
}

// ── Build UI controls ──────────────────────────────────────────────────────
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

const paletteButtons = new Map<PaletteName, HTMLButtonElement>();
for (const name of PALETTE_NAMES) {
  const btn = document.createElement('button');
  btn.type = 'button';
  btn.className = `nf-btn${name === activePalette ? ' active' : ''}`;
  btn.textContent = name;
  btn.addEventListener('click', () => setPalette(name));
  paletteButtons.set(name, btn);
  paletteButtonsEl.appendChild(btn);
}

const genreButtons = new Map<string, HTMLButtonElement>();
for (const g of LIVE_GENRES) {
  const btn = document.createElement('button');
  btn.type = 'button';
  btn.className = 'nf-genre-btn';
  btn.innerHTML = `<span class="freq">${g.frequencyMhz.toFixed(1)} MHz · ${g.defaultBpm} BPM</span><span class="name">${g.displayName}</span>`;
  btn.addEventListener('click', () => {
    radio.selectGenre(g.slug);
    syncControls();
  });
  genreButtons.set(g.slug, btn);
  genreStripEl.appendChild(btn);
}

for (const chip of MOOD_CHIPS) {
  const btn = document.createElement('button');
  btn.type = 'button';
  btn.className = 'nf-chip';
  btn.textContent = chip;
  btn.addEventListener('click', () => {
    promptInput.value = chip;
    radio.directPrompt(chip);
  });
  moodChipsEl.appendChild(btn);
}

function setLayout(name: LayoutName) {
  activeLayout = name;
  layoutButtons.forEach((btn, k) => btn.classList.toggle('active', k === name));
}

function setPalette(name: PaletteName) {
  activePalette = name;
  paletteButtons.forEach((btn, k) => btn.classList.toggle('active', k === name));
  const p = PALETTES[name];
  document.documentElement.style.setProperty('--accent', p.main);
}

btnCycleLayout.addEventListener('click', () => {
  const idx = (LAYOUT_NAMES.indexOf(activeLayout) + 1) % LAYOUT_NAMES.length;
  setLayout(LAYOUT_NAMES[idx]);
});

btnCyclePalette.addEventListener('click', () => {
  const idx = (PALETTE_NAMES.indexOf(activePalette) + 1) % PALETTE_NAMES.length;
  setPalette(PALETTE_NAMES[idx]);
});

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

(['energy', 'static', 'tape', 'rain'] as const).forEach((macro: MacroName) => {
  const { input, val } = sliders[macro as 'energy' | 'static' | 'tape' | 'rain'];
  input.addEventListener('input', () => {
    const v = parseFloat(input.value);
    val.textContent = `${Math.round(v * 100)}%`;
    radio.setMacro(macro, v);
  });
});

promptForm.addEventListener('submit', (e) => {
  e.preventDefault();
  const text = promptInput.value.trim();
  if (!text) return;
  radio.directPrompt(text);
  promptInput.value = '';
});

function syncControls() {
  const s = radio.snapshot;
  const t = radio.transport;
  setTransportState(t);

  btnPlay.classList.toggle('active', t.playing);
  btnStop.classList.toggle('active', !t.playing);
  btnRec.classList.toggle('active', t.recording);

  stationMetaEl.textContent = `${s.frequency_mhz.toFixed(1)} MHz · ${s.current_genre.replace(/-/g, ' ').toUpperCase()}`;

  genreButtons.forEach((btn, slug) => {
    btn.classList.toggle('active', slug === s.current_genre);
  });

  if (document.activeElement !== sliders.energy.input) {
    sliders.energy.input.value = String(s.energy);
    sliders.energy.val.textContent = `${Math.round(s.energy * 100)}%`;
  }
  if (document.activeElement !== sliders.static.input) {
    sliders.static.input.value = String(s.radio_static);
    sliders.static.val.textContent = `${Math.round(s.radio_static * 100)}%`;
  }
  if (document.activeElement !== sliders.tape.input) {
    sliders.tape.input.value = String(s.tape_wear);
    sliders.tape.val.textContent = `${Math.round(s.tape_wear * 100)}%`;
  }
  if (document.activeElement !== sliders.rain.input) {
    sliders.rain.input.value = String(s.ambience);
    sliders.rain.val.textContent = `${Math.round(s.ambience * 100)}%`;
  }
}

radio.subscribe(syncControls);
syncControls();

// ── Render loop ────────────────────────────────────────────────────────────
void loadScreenFont();

let lastMs = performance.now();
function loop(nowMs: number) {
  const dt = Math.min(0.1, (nowMs - lastMs) / 1000);
  lastMs = nowMs;
  radio.tick(dt);
  setTransportState(radio.transport);
  drawScreen(
    ctx,
    radio.snapshot,
    radio.controls,
    nowMs / 1000,
    activeLayout,
    PALETTES[activePalette],
    radio.world,
  );
  requestAnimationFrame(loop);
}
requestAnimationFrame(loop);
