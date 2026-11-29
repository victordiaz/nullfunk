import { useEffect, useMemo, useRef, useState, useSyncExternalStore, type FormEvent } from 'react';
import {
  LAYOUT_NAMES,
  LIVE_GENRES,
  PALETTE_NAMES,
  PALETTES,
  radio,
  type GenreFamily,
  type LayoutName,
  type LiveGenre,
  type PaletteName,
} from '@nullfunk/screen';
import { wasmAudio } from '../audio/wasmAudioEngine';
import { ACTIVE_MODEL_PHASES, DSP_MACROS, useRadioUi } from './useRadioUi';

const MOODS = ['salty green', 'spicy berlin', '3 AM ash rain', 'velvet rust'] as const;
const FAMILIES: readonly ('All' | GenreFamily)[] = ['All', 'Club', 'Groove', 'Ambient', 'Bass', 'Synth', 'Guitar', 'Classical'];

/** Make sure the Rust synth is sounding (every call here comes from a click). */
function play() {
  const { phase } = wasmAudio.getState();
  if (phase !== 'running' && phase !== 'loading') void wasmAudio.unlockAndPlay();
}

interface SynthOverlayProps {
  open: boolean;
  onClose: () => void;
}

/**
 * The music synth: 28-genre bank, seven DSP faders, screen mode + palette,
 * transport and the AI field-log prompt. A glass sheet over the presentation,
 * toggled with TAB (hidden by default).
 */
export function SynthOverlay({ open, onClose }: SynthOverlayProps) {
  const ui = useRadioUi();
  const audio = useSyncExternalStore(wasmAudio.subscribe, wasmAudio.getState);
  const screen = useSyncExternalStore(radio.subscribe, () => `${radio.layout}|${radio.palette}`);
  const [layout, palette] = screen.split('|') as [LayoutName, PaletteName];
  const [family, setFamily] = useState<'All' | GenreFamily>('All');
  const [prompt, setPrompt] = useState('');
  const [now, setNow] = useState(() => Date.now());
  const input = useRef<HTMLInputElement>(null);

  const m = ui.modelActivity;
  const busy = ACTIVE_MODEL_PHASES.has(m.phase);
  useEffect(() => {
    if (!busy) return;
    const id = window.setInterval(() => setNow(Date.now()), 100);
    return () => window.clearInterval(id);
  }, [busy]);

  const genres = useMemo(() => (family === 'All' ? LIVE_GENRES : LIVE_GENRES.filter((g) => g.family === family)), [family]);
  const running = audio.phase === 'running';

  const pickGenre = (slug: LiveGenre) => {
    play();
    radio.selectGenre(slug);
  };
  const seek = (dir: 1 | -1) => {
    play();
    radio.seek(dir);
  };
  const transmit = (text: string) => {
    if (!text.trim() || audio.directing) return;
    void wasmAudio.directPrompt(text);
  };
  const submit = (e: FormEvent) => {
    e.preventDefault();
    transmit(prompt);
    setPrompt('');
  };

  const timing = busy && m.startedAtMs ? `${((now - m.startedAtMs) / 1000).toFixed(1)}s` : m.lastLatencyMs !== undefined ? `${m.lastLatencyMs}ms` : '';

  return (
    <section className={`synth ${open ? 'open' : ''}`} aria-label="Music synth" aria-hidden={!open} inert={!open}>
      <div className="synth-sheet">
        {/* station + transport + model */}
        <header className="synth-top">
          <div className="synth-station">
            <button className="cut icon-btn" onClick={() => seek(-1)} title="Previous station" aria-label="Previous station">
              ‹
            </button>
            <div className="synth-freq">
              <strong>{ui.frequencyMhz.toFixed(1)}</strong>
              <span>
                {ui.stationName} · {ui.bpm} · {ui.key}
              </span>
            </div>
            <button className="cut icon-btn" onClick={() => seek(1)} title="Next station" aria-label="Next station">
              ›
            </button>
          </div>

          <div className="synth-transport">
            <button
              className={`cut icon-btn ${running ? 'on' : ''}`}
              onClick={() => (running ? wasmAudio.pause() : play())}
              title={running ? 'Pause' : 'Play'}
              aria-label={running ? 'Pause' : 'Play'}
            >
              {running ? '❚❚' : '▶'}
            </button>
            <button
              className={`cut icon-btn rec ${ui.recording ? 'on' : ''}`}
              onClick={() => radio.transportAction('rec')}
              title="Record"
              aria-label="Record"
            >
              ●
            </button>
          </div>

          <div className={`synth-model phase-${m.phase}`} title={`${m.modelName} — ${m.detail}`}>
            {busy ? (
              <span className="eq-bars" aria-hidden="true">
                <i />
                <i />
                <i />
              </span>
            ) : (
              <span className="model-dot" />
            )}
            <span>{m.backend}</span>
            {timing && <em>{timing}</em>}
          </div>

          <button className="cut synth-close" onClick={onClose} title="Close (TAB)" aria-label="Close synth">
            TAB
          </button>
        </header>

        <div className="synth-body">
          {/* genre bank */}
          <div className="synth-genres">
            <nav className="synth-families" aria-label="Genre family">
              {FAMILIES.map((f) => (
                <button key={f} className={family === f ? 'on' : ''} onClick={() => setFamily(f)}>
                  {f}
                </button>
              ))}
            </nav>
            <div className="synth-pills">
              {genres.map((g) => (
                <button
                  key={g.slug}
                  className={`cut ${g.slug === ui.genre ? 'on' : ''}`}
                  onClick={() => pickGenre(g.slug)}
                  title={`${g.stationName} · ${g.frequencyMhz.toFixed(1)} MHz · ${g.defaultBpm} BPM · ${g.defaultKey}`}
                >
                  {g.displayName}
                </button>
              ))}
            </div>
          </div>

          {/* DSP faders */}
          <div className="synth-faders">
            {DSP_MACROS.map((mac) => {
              const v = mac.value(ui);
              return (
                <label key={mac.id} className="fader" title={`${mac.name} · ${mac.format(v)}`}>
                  <output>{mac.format(v)}</output>
                  <input
                    type="range"
                    min={0}
                    max={1}
                    step={0.01}
                    value={Number.isFinite(v) ? v : 0}
                    onChange={(e) => radio.setMacro(mac.id, Number(e.target.value))}
                    aria-label={mac.name}
                  />
                  <span>{mac.tag}</span>
                </label>
              );
            })}
          </div>

          {/* screen look */}
          <div className="synth-screen">
            <div className="synth-modes">
              {LAYOUT_NAMES.map((name) => (
                <button key={name} className={layout === name ? 'on' : ''} onClick={() => radio.setLayout(name)}>
                  {name}
                </button>
              ))}
            </div>
            <div className="synth-swatches">
              {PALETTE_NAMES.map((name) => (
                <button
                  key={name}
                  className={palette === name ? 'on' : ''}
                  onClick={() => radio.setPalette(name)}
                  title={name}
                  aria-label={name}
                  style={{ ['--swatch' as string]: PALETTES[name].main }}
                />
              ))}
            </div>
          </div>
        </div>

        {/* field log prompt */}
        <form className="cut synth-prompt" onSubmit={submit}>
          <input
            ref={input}
            value={prompt}
            onChange={(e) => setPrompt(e.target.value)}
            placeholder="A mood, a scene, a tempo…"
            disabled={audio.directing}
            aria-label="Field log prompt for the AI DJ"
          />
          <div className="synth-moods">
            {MOODS.map((mood) => (
              <button key={mood} type="button" disabled={audio.directing} onClick={() => transmit(mood)}>
                {mood}
              </button>
            ))}
          </div>
          <button type="submit" className="synth-send" disabled={audio.directing || !prompt.trim()} aria-label="Transmit">
            {audio.directing ? <span className="spinner" aria-hidden="true" /> : '↵'}
          </button>
        </form>
      </div>
    </section>
  );
}
