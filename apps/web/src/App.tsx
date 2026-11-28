import { useEffect, useState, useSyncExternalStore, type FormEvent } from 'react';
import { Leva } from 'leva';
import { LAYOUT_NAMES, type LayoutName } from '@nullfunk/screen';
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

export default function App() {
  const [shotId, setShotId] = useState(sceneData.shots[0].id);
  const [depthOfField, setDepthOfField] = useState(true);
  const [glow, setGlow] = useState(false);
  const [compare, setCompare] = useState(0);
  const [layout, setLayout] = useState<LayoutName>('Classic');
  const [prompt, setPrompt] = useState('');

  const audioState = useSyncExternalStore(wasmAudio.subscribe, wasmAudio.getState);
  const shot = sceneData.shots.find((s) => s.id === shotId) ?? sceneData.shots[0];

  useEffect(() => {
    void wasmAudio.init();
  }, []);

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

  const isPlaying = audioState.phase === 'running';

  return (
    <div className="app">
      {/* debug panel (leva): display palettes, hologram, 28 genres */}
      <Leva titleBar={{ title: 'Debug', position: { x: 0, y: 52 } }} collapsed />
      <header className="bar">
        <div className="title">
          <strong>NULLFUNK NF-01</strong> <span>3D hardware · WASM audio + offline AI DJ</span>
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

          <span
            className={`pill ${audioState.llamaReady ? 'ready' : ''}`}
            title="Active offline AI DJ inference backend"
          >
            {audioState.backendLabel}
            {audioState.lastLatencyMs !== null ? ` · ${audioState.lastLatencyMs}ms` : ''}
          </span>
        </div>

        <nav className="shots">
          {sceneData.shots.map((s) => (
            <button
              key={s.id}
              className={s.id === shot.id ? 'active' : ''}
              onClick={() => setShotId(s.id)}
              title={s.reframed ? 'Same framing of the radio as the Cycles shot, with the radio in its hero spot' : undefined}
            >
              {s.label}
            </button>
          ))}
        </nav>
      </header>

      {/* The stage keeps the render aspect so the Cycles comparison lines up. */}
      <main className="stage-wrap">
        <div className="stage" style={{ aspectRatio: `${width} / ${height}` }}>
          <Viewer
            shot={shot}
            depthOfField={depthOfField}
            glow={glow}
            layout={layout}
            onLayoutChange={setLayout}
          />
          {shot.reference && compare > 0 && (
            <img className="reference" src={`${import.meta.env.BASE_URL}${shot.reference}`} style={{ opacity: compare }} alt="Cycles render" />
          )}
        </div>
      </main>

      {/* Survivor Field Log / AI DJ Bar + OLED Layout Switcher */}
      <section className="dj-bar">
        <div className="layout-pills" role="group" aria-label="OLED screen layout">
          <span className="bar-label">OLED</span>
          {LAYOUT_NAMES.map((name) => (
            <button
              key={name}
              type="button"
              className={layout === name ? 'active' : ''}
              onClick={() => setLayout(name)}
            >
              {name}
            </button>
          ))}
        </div>

        <form className="dj-form" onSubmit={handleSubmitPrompt}>
          <input
            type="text"
            className="dj-input"
            value={prompt}
            onChange={(e) => setPrompt(e.target.value)}
            placeholder="Survivor field log / mood… (e.g. cold fog over Tempelhof, 128 BPM)"
            disabled={audioState.directing}
          />
          <button
            type="submit"
            className="dj-send"
            disabled={audioState.directing || !prompt.trim()}
          >
            {audioState.directing ? 'STEERING…' : 'TRANSMIT'}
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
      </section>

      <footer className="bar">
        <label>
          <input type="checkbox" checked={depthOfField} onChange={(e) => setDepthOfField(e.target.checked)} /> Depth of field
        </label>
        <label>
          <input type="checkbox" checked={glow} onChange={(e) => setGlow(e.target.checked)} /> Display glow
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
        <span className="hint">Drag knobs or scroll over them · click + / − to seek · press Play · drag elsewhere to orbit</span>
      </footer>
    </div>
  );
}
