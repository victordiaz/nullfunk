import { useEffect, useMemo, useState, useSyncExternalStore, type FormEvent } from 'react';
import { Leva } from 'leva';
import {
  GENRE_BPM,
  GENRE_BY_SLUG,
  LAYOUT_NAMES,
  LIVE_GENRES,
  PALETTE_NAMES,
  PALETTES,
  radio,
  type GenreFamily,
  type LayoutName,
  type LiveGenre,
  type MacroName,
  type ModelActivity,
  type ModelPhase,
  type PaletteName,
} from '@nullfunk/screen';
import { Viewer } from './components/Viewer';
import { sceneData } from './sceneData';
import { wasmAudio } from './audio/wasmAudioEngine';

const { width, height } = sceneData.render;

const QUICK_MOODS = [
  'salty green',
  'spicy berlin',
  '3 AM ash rain',
  'velvet rust',
] as const;

const GENRE_FAMILIES: readonly ('ALL' | GenreFamily)[] = [
  'ALL',
  'Club',
  'Groove',
  'Ambient',
  'Bass',
  'Synth',
  'Guitar',
  'Classical',
];

const ACTIVE_MODEL_PHASES = new Set<ModelPhase>([
  'loading',
  'thinking',
  'generating',
  'applying',
]);

interface RadioUiState {
  frequencyMhz: number;
  stationName: string;
  genre: LiveGenre;
  key: string;
  bpm: number;
  energy: number;
  radioStatic: number;
  tapeWear: number;
  rain: number;
  reverb: number;
  delay: number;
  cutoff: number;
  playing: boolean;
  recording: boolean;
  modelActivity: ModelActivity;
}

function normalizeCutoff(raw: number | undefined): number {
  if (raw === undefined || !Number.isFinite(raw)) return 0.68;
  if (raw <= 1) return Math.max(0, Math.min(1, raw));
  // Inverse of 120 * 150^v
  const v = Math.log(Math.max(80, raw) / 120) / Math.log(150);
  return Math.max(0, Math.min(1, v));
}

function formatCutoffHz(norm: number): string {
  const hz = Math.round(120 * Math.pow(150, Math.max(0, Math.min(1, norm))));
  if (hz >= 1000) return `${(hz / 1000).toFixed(1)}kHz`;
  return `${hz}Hz`;
}

function readRadioUiState(): RadioUiState {
  const s = radio.snapshot;
  const gInfo = GENRE_BY_SLUG[s.current_genre];
  return {
    frequencyMhz: s.frequency_mhz,
    stationName: s.station_name,
    genre: s.current_genre,
    key: s.current_key || gInfo?.defaultKey || 'F minor',
    bpm: Math.round(s.bpm ?? GENRE_BPM[s.current_genre] ?? 124),
    energy: s.energy,
    radioStatic: s.radio_static,
    tapeWear: s.tape_wear,
    rain: s.ambience,
    reverb: s.reverb_mix ?? s.space_macro ?? 0.34,
    delay: s.delay_mix ?? 0.32,
    cutoff: normalizeCutoff(s.filter_cutoff),
    playing: radio.transport.playing,
    recording: radio.transport.recording,
    modelActivity: { ...radio.modelActivity },
  };
}

function sameRadioUiState(a: RadioUiState, b: RadioUiState): boolean {
  return (
    Math.abs(a.frequencyMhz - b.frequencyMhz) < 0.05 &&
    a.stationName === b.stationName &&
    a.genre === b.genre &&
    a.key === b.key &&
    a.bpm === b.bpm &&
    Math.abs(a.energy - b.energy) < 0.005 &&
    Math.abs(a.radioStatic - b.radioStatic) < 0.005 &&
    Math.abs(a.tapeWear - b.tapeWear) < 0.005 &&
    Math.abs(a.rain - b.rain) < 0.005 &&
    Math.abs(a.reverb - b.reverb) < 0.005 &&
    Math.abs(a.delay - b.delay) < 0.005 &&
    Math.abs(a.cutoff - b.cutoff) < 0.005 &&
    a.playing === b.playing &&
    a.recording === b.recording &&
    a.modelActivity.phase === b.modelActivity.phase &&
    a.modelActivity.backend === b.modelActivity.backend &&
    a.modelActivity.modelName === b.modelActivity.modelName &&
    a.modelActivity.detail === b.modelActivity.detail &&
    a.modelActivity.startedAtMs === b.modelActivity.startedAtMs &&
    a.modelActivity.lastLatencyMs === b.modelActivity.lastLatencyMs
  );
}

interface MacroSpec {
  id: MacroName;
  label: string;
  value: (ui: RadioUiState) => number;
  format: (v: number) => string;
}

const DSP_MACROS: readonly MacroSpec[] = [
  { id: 'energy', label: 'ENERGY', value: (u) => u.energy, format: (v) => `${Math.round(v * 100)}%` },
  { id: 'radio_static', label: 'STATIC', value: (u) => u.radioStatic, format: (v) => `${Math.round(v * 100)}%` },
  { id: 'tape_wear', label: 'TAPE', value: (u) => u.tapeWear, format: (v) => `${Math.round(v * 100)}%` },
  { id: 'rain', label: 'RAIN', value: (u) => u.rain, format: (v) => `${Math.round(v * 100)}%` },
  { id: 'reverb', label: 'REVERB', value: (u) => u.reverb, format: (v) => `${Math.round(v * 100)}%` },
  { id: 'delay', label: 'DELAY', value: (u) => u.delay, format: (v) => `${Math.round(v * 100)}%` },
  { id: 'cutoff', label: 'CUTOFF', value: (u) => u.cutoff, format: formatCutoffHz },
];

export default function App() {
  const [shotId, setShotId] = useState(sceneData.shots[0].id);
  const [depthOfField, setDepthOfField] = useState(true);
  const [glow, setGlow] = useState(false);
  const [compare, setCompare] = useState(0);
  const [layout, setLayout] = useState<LayoutName>('Wireframe');
  const [palette, setPalette] = useState<PaletteName>('NF-01 Amber');
  const [consoleOpen, setConsoleOpen] = useState(true);
  const [familyFilter, setFamilyFilter] = useState<'ALL' | GenreFamily>('ALL');
  const [prompt, setPrompt] = useState('');
  const [ui, setUi] = useState<RadioUiState>(() => readRadioUiState());
  const [nowMs, setNowMs] = useState(() => Date.now());

  const audioState = useSyncExternalStore(wasmAudio.subscribe, wasmAudio.getState);
  const shot = sceneData.shots.find((s) => s.id === shotId) ?? sceneData.shots[0];

  useEffect(() => {
    void wasmAudio.init();
  }, []);

  useEffect(() => {
    const sync = () => {
      const next = readRadioUiState();
      setUi((prev) => (sameRadioUiState(prev, next) ? prev : next));
    };
    const unsub = radio.subscribe(sync);
    return unsub;
  }, []);

  const modelBusy = ACTIVE_MODEL_PHASES.has(ui.modelActivity.phase);
  useEffect(() => {
    if (!modelBusy) return;
    setNowMs(Date.now());
    const id = window.setInterval(() => setNowMs(Date.now()), 100);
    return () => window.clearInterval(id);
  }, [modelBusy]);

  const handleLayoutChange = (next: LayoutName) => {
    setLayout(next);
    radio.setLayout(next);
  };

  const handlePaletteChange = (next: PaletteName) => {
    setPalette(next);
    radio.setPalette(next);
  };

  const handleSelectGenre = (slug: LiveGenre) => {
    if (audioState.phase === 'idle' || audioState.phase === 'ready') {
      void wasmAudio.unlockAndPlay();
    }
    radio.selectGenre(slug);
  };

  const handleSeek = (dir: 1 | -1) => {
    if (audioState.phase === 'idle' || audioState.phase === 'ready') {
      void wasmAudio.unlockAndPlay();
    }
    radio.seek(dir);
  };

  const handleTransport = (action: 'play' | 'stop' | 'rec') => {
    radio.transportAction(action);
  };

  const handleMacroChange = (name: MacroName, value: number) => {
    radio.setMacro(name, value);
  };

  const handleSubmitPrompt = (e: FormEvent) => {
    e.preventDefault();
    if (!prompt.trim() || audioState.directing) return;
    void wasmAudio.directPrompt(prompt);
    setPrompt('');
  };

  const handleMoodChip = (mood: string) => {
    if (audioState.directing) return;
    void wasmAudio.directPrompt(mood);
  };

  const filteredGenres = useMemo(() => {
    if (familyFilter === 'ALL') return LIVE_GENRES;
    return LIVE_GENRES.filter((g) => g.family === familyFilter);
  }, [familyFilter]);

  const isPlaying = audioState.phase === 'running';
  const activeActivity = ui.modelActivity;
  const elapsedSec =
    modelBusy && activeActivity.startedAtMs
      ? Math.max(0, (nowMs - activeActivity.startedAtMs) / 1000)
      : null;

  const phaseLabel =
    activeActivity.phase === 'loading'
      ? 'LOADING'
      : activeActivity.phase === 'thinking'
        ? 'THINKING'
        : activeActivity.phase === 'generating'
          ? 'GENERATING'
          : activeActivity.phase === 'applying'
            ? 'APPLYING'
            : activeActivity.phase === 'fallback'
              ? 'FALLBACK'
              : activeActivity.phase === 'error'
                ? 'ERROR'
                : 'READY';

  return (
    <div className="app">
      {/* Debug panel (Leva): fine brightness, hologram, mock fallback */}
      <Leva titleBar={{ title: 'Debug', position: { x: 0, y: 52 } }} collapsed />

      <header className="bar nf-header">
        <div className="brand">
          <span className="brand-badge">NF-01</span>
          <div className="brand-text">
            <strong>NULLFUNK</strong>
            <span>AUTONOMOUS RADIO-SYNTH</span>
          </div>
        </div>

        <div className="status-pills">
          <button
            type="button"
            className={`pill pill-audio ${isPlaying ? 'live' : ''}`}
            onClick={() => void wasmAudio.togglePlay()}
            title={isPlaying ? 'Pause WASM audio engine' : 'Start WASM audio engine'}
          >
            <span className="dot" />
            {isPlaying
              ? 'WASM LIVE'
              : audioState.phase === 'loading'
                ? 'BOOTING…'
                : 'CLICK PLAY'}
          </button>

          <span
            className={`pill ${audioState.sf2Status === 'ready' ? 'ready' : ''}`}
            title="TimGM6mb SoundFont2 acoustic instrument bank"
          >
            {audioState.sf2Status === 'ready'
              ? 'SF2 READY'
              : audioState.sf2Status === 'loading'
                ? 'SF2 LOADING…'
                : 'SYNTH CORE'}
          </span>

          <div
            className={`pill model-pill phase-${activeActivity.phase}`}
            title={`${activeActivity.backend} · ${activeActivity.modelName} — ${activeActivity.detail}`}
          >
            {modelBusy ? (
              <>
                <span className="pulse-dot" />
                <span className="eq-bars" aria-hidden="true">
                  <i />
                  <i />
                  <i />
                </span>
                <span className="model-text">
                  {activeActivity.backend} · {phaseLabel}
                </span>
                {elapsedSec !== null && (
                  <span className="model-timer">{elapsedSec.toFixed(1)}s</span>
                )}
              </>
            ) : activeActivity.phase === 'fallback' ? (
              <>
                <span className="diamond-dot" aria-hidden="true">◇</span>
                <span className="model-text">{activeActivity.backend}</span>
                {activeActivity.lastLatencyMs !== undefined && (
                  <span className="model-timer">{activeActivity.lastLatencyMs}ms</span>
                )}
              </>
            ) : activeActivity.phase === 'error' ? (
              <>
                <span className="solid-dot err" />
                <span className="model-text">AI ERR</span>
              </>
            ) : (
              <>
                <span className="solid-dot" />
                <span className="model-text">{activeActivity.backend}</span>
                {activeActivity.lastLatencyMs !== undefined && (
                  <span className="model-timer">{activeActivity.lastLatencyMs}ms</span>
                )}
              </>
            )}
          </div>
        </div>

        <nav className="shots" aria-label="Camera presets">
          {sceneData.shots.map((s) => (
            <button
              key={s.id}
              type="button"
              className={s.id === shot.id ? 'active' : ''}
              onClick={() => setShotId(s.id)}
              title={
                s.reframed
                  ? 'Same framing of the radio as the Cycles shot, with the radio in its hero spot'
                  : undefined
              }
            >
              {s.label}
            </button>
          ))}
        </nav>

        <button
          type="button"
          className={`console-toggle ${consoleOpen ? 'open' : ''}`}
          onClick={() => setConsoleOpen((v) => !v)}
          aria-expanded={consoleOpen}
        >
          <span className="toggle-led" />
          CONSOLE {consoleOpen ? '▾' : '▸'}
        </button>
      </header>

      {/* 3D Hardware Stage */}
      <main className="stage-wrap">
        <div className="stage" style={{ aspectRatio: `${width} / ${height}` }}>
          <Viewer
            shot={shot}
            depthOfField={depthOfField}
            glow={glow}
            layout={layout}
            palette={palette}
            onLayoutChange={handleLayoutChange}
            onPaletteChange={handlePaletteChange}
          />
          {shot.reference && compare > 0 && (
            <img
              className="reference"
              src={`${import.meta.env.BASE_URL}${shot.reference}`}
              style={{ opacity: compare }}
              alt="Cycles render"
            />
          )}
        </div>
      </main>

      {/* NF-01 Industrial Instrument Control Console */}
      {consoleOpen && (
        <section className="nf-console" aria-label="NF-01 Control Console">
          {/* Top strip: Visual Mode, Palettes, Transport & Station Telemetry */}
          <div className="console-row console-top">
            <div className="console-group">
              <span className="group-label">OLED MODE</span>
              <div className="btn-strip" role="group" aria-label="OLED visual mode">
                {LAYOUT_NAMES.map((name) => (
                  <button
                    key={name}
                    type="button"
                    className={`nf-btn ${layout === name ? 'active' : ''}`}
                    onClick={() => handleLayoutChange(name)}
                  >
                    {name}
                  </button>
                ))}
              </div>
            </div>

            <div className="console-group">
              <span className="group-label">PALETTE</span>
              <div className="palette-strip" role="group" aria-label="OLED palette">
                {PALETTE_NAMES.map((name) => {
                  const pal = PALETTES[name];
                  return (
                    <button
                      key={name}
                      type="button"
                      className={`swatch-btn ${palette === name ? 'active' : ''}`}
                      onClick={() => handlePaletteChange(name)}
                      title={name}
                    >
                      <span
                        className="swatch-dot"
                        style={{ backgroundColor: pal.main, boxShadow: `0 0 6px ${pal.main}` }}
                      />
                      <span className="swatch-name">{name.replace('NF-01 ', '')}</span>
                    </button>
                  );
                })}
              </div>
            </div>

            <div className="console-group transport-group">
              <span className="group-label">TRANSPORT</span>
              <div className="btn-strip">
                <button
                  type="button"
                  className={`nf-btn transport-play ${isPlaying ? 'active-green' : ''}`}
                  onClick={() => handleTransport('play')}
                >
                  ▶ PLAY
                </button>
                <button
                  type="button"
                  className={`nf-btn ${!isPlaying ? 'active-amber' : ''}`}
                  onClick={() => handleTransport('stop')}
                >
                  ■ STOP
                </button>
                <button
                  type="button"
                  className={`nf-btn transport-rec ${ui.recording ? 'active-red' : ''}`}
                  onClick={() => handleTransport('rec')}
                >
                  ● REC
                </button>
              </div>
            </div>

            <div className="station-readout">
              <span className="readout-freq">{ui.frequencyMhz.toFixed(1)} MHz</span>
              <span className="readout-meta">
                {ui.bpm} BPM · {ui.key}
              </span>
              <span className="readout-station">{ui.stationName}</span>
            </div>
          </div>

          {/* Middle strip: 28-Genre Switcher + 7 DSP Macro Sliders */}
          <div className="console-grid">
            {/* Genre Bank */}
            <div className="panel-card genre-panel">
              <div className="panel-head">
                <span className="group-label">GENRE BANK (28)</span>
                <div className="genre-nav">
                  <button
                    type="button"
                    className="nf-btn compact"
                    onClick={() => handleSeek(-1)}
                    title="Previous station"
                  >
                    ◀ PREV
                  </button>
                  <select
                    className="nf-select"
                    aria-label="Select genre"
                    value={ui.genre}
                    onChange={(e) => handleSelectGenre(e.target.value as LiveGenre)}
                  >
                    {LIVE_GENRES.map((g) => (
                      <option key={g.slug} value={g.slug}>
                        {g.frequencyMhz.toFixed(1)} · {g.displayName} ({g.defaultBpm} BPM · {g.defaultKey})
                      </option>
                    ))}
                  </select>
                  <button
                    type="button"
                    className="nf-btn compact"
                    onClick={() => handleSeek(1)}
                    title="Next station"
                  >
                    NEXT ▶
                  </button>
                </div>
                <div className="family-tabs" role="group" aria-label="Filter by genre family">
                  {GENRE_FAMILIES.map((fam) => (
                    <button
                      key={fam}
                      type="button"
                      className={`fam-btn ${familyFilter === fam ? 'active' : ''}`}
                      onClick={() => setFamilyFilter(fam)}
                    >
                      {fam}
                    </button>
                  ))}
                </div>
              </div>

              <div className="genre-pills">
                {filteredGenres.map((g) => {
                  const active = g.slug === ui.genre;
                  return (
                    <button
                      key={g.slug}
                      type="button"
                      className={`genre-pill ${active ? 'active' : ''}`}
                      onClick={() => handleSelectGenre(g.slug)}
                      title={`${g.stationName} · ${g.frequencyMhz.toFixed(1)} MHz · ${g.defaultBpm} BPM · ${g.defaultKey}`}
                    >
                      <span className="gp-name">{g.displayName}</span>
                      <span className="gp-meta">
                        {g.defaultBpm} · {g.defaultKey.replace(' minor', 'm').replace(' major', 'M')}
                      </span>
                    </button>
                  );
                })}
              </div>
            </div>

            {/* 7 DSP Macro Sliders */}
            <div className="panel-card dsp-panel">
              <div className="panel-head">
                <span className="group-label">DSP MACROS</span>
                <span className="panel-sub">REAL-TIME ENGINE STEERING</span>
              </div>
              <div className="macro-grid">
                {DSP_MACROS.map((m) => {
                  const val = m.value(ui);
                  return (
                    <label key={m.id} className="macro-row">
                      <span className="macro-name">{m.label}</span>
                      <input
                        type="range"
                        className="macro-slider"
                        min={0}
                        max={1}
                        step={0.01}
                        value={Number.isFinite(val) ? val : 0}
                        onChange={(e) => handleMacroChange(m.id, Number(e.target.value))}
                      />
                      <span className="macro-val">{m.format(val)}</span>
                    </label>
                  );
                })}
              </div>
            </div>
          </div>

          {/* Bottom strip: Survivor Field Log / AI DJ Prompt + Live Model Telemetry */}
          <div className="console-row dj-row">
            <form className="dj-form" onSubmit={handleSubmitPrompt}>
              <span className="group-label">FIELD LOG</span>
              <input
                type="text"
                className="dj-input"
                value={prompt}
                onChange={(e) => setPrompt(e.target.value)}
                placeholder="Type any mood, scene, or BPM… (e.g. cold fog over Tempelhof, 128 BPM)"
                disabled={audioState.directing}
              />
              <button
                type="submit"
                className={`dj-send ${audioState.directing ? 'busy' : ''}`}
                disabled={audioState.directing || !prompt.trim()}
              >
                {audioState.directing ? (
                  <>
                    <span className="spinner" aria-hidden="true" />
                    THINKING…
                  </>
                ) : (
                  'TRANSMIT'
                )}
              </button>
            </form>

            <div className="mood-chips">
              {QUICK_MOODS.map((mood) => (
                <button
                  key={mood}
                  type="button"
                  className="chip"
                  disabled={audioState.directing}
                  onClick={() => handleMoodChip(mood)}
                >
                  {mood}
                </button>
              ))}
            </div>

            <div className={`model-detail-line phase-${activeActivity.phase}`}>
              <span className="mdl-badge">{activeActivity.backend}</span>
              <span className="mdl-model">{activeActivity.modelName}</span>
              <span className="mdl-sep">//</span>
              <span className="mdl-text">{activeActivity.detail}</span>
              {elapsedSec !== null ? (
                <span className="mdl-time">{elapsedSec.toFixed(1)}s</span>
              ) : activeActivity.lastLatencyMs !== undefined ? (
                <span className="mdl-time">{activeActivity.lastLatencyMs}ms</span>
              ) : null}
            </div>
          </div>
        </section>
      )}

      <footer className="bar nf-footer">
        <label>
          <input
            type="checkbox"
            checked={depthOfField}
            onChange={(e) => setDepthOfField(e.target.checked)}
          />
          Depth of field
        </label>
        <label>
          <input
            type="checkbox"
            checked={glow}
            onChange={(e) => setGlow(e.target.checked)}
          />
          Display glow
        </label>
        <label className={shot.reference ? '' : 'disabled'}>
          Compare with Cycles
          <input
            type="range"
            min={0}
            max={1}
            step={0.01}
            value={compare}
            disabled={!shot.reference}
            onChange={(e) => setCompare(Number(e.target.value))}
          />
        </label>
        <span className="hint">
          Drag 3D knobs or scroll · click +/− to seek · drag scene to orbit
        </span>
      </footer>
    </div>
  );
}
