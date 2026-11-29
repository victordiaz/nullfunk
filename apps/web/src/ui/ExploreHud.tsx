import { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { radio } from '@nullfunk/screen';
import { wasmAudio } from '../audio/wasmAudioEngine';
import { startTourFilm } from '../film/tour';
import type { Shot } from '../scene/sceneData';

interface ExploreHudProps {
  shots: Shot[];
  shotId: string;
  onShot: (id: string) => void;
  synthOpen: boolean;
  onToggleSynth: () => void;
}

/** Compact explore HUD: station readout (click = play/pause), camera selector, film, synth (TAB). */
export function ExploreHud({ shots, shotId, onShot, synthOpen, onToggleSynth }: ExploreHudProps) {
  const freq = useSyncExternalStore(radio.subscribe, () => radio.snapshot.frequency_mhz.toFixed(1));
  const audio = useSyncExternalStore(wasmAudio.subscribe, wasmAudio.getState);
  const live = audio.phase === 'running';
  const [menu, setMenu] = useState(false);
  const menuRef = useRef<HTMLDivElement>(null);
  const current = shots.find((s) => s.id === shotId) ?? shots[0];

  useEffect(() => {
    if (!menu) return;
    const close = (e: PointerEvent) => {
      if (!menuRef.current?.contains(e.target as Node)) setMenu(false);
    };
    window.addEventListener('pointerdown', close);
    return () => window.removeEventListener('pointerdown', close);
  }, [menu]);

  return (
    <>
      <div className="hud-top">
        <button
          className="cut hud-brand"
          onClick={() => (live ? wasmAudio.pause() : void wasmAudio.unlockAndPlay())}
          title={live ? 'Live synth · click to pause' : 'Click to start the synth'}
        >
          <span className={`hud-dot ${live ? 'live' : ''}`} />
          <strong>NF-01</strong>
          <span>{freq}</span>
        </button>

        <div className="hud-right">
          <div className="hud-select" ref={menuRef}>
            <button className="cut hud-select-btn" onClick={() => setMenu((v) => !v)} aria-haspopup="listbox" aria-expanded={menu}>
              <span>{current.label}</span>
              <i aria-hidden="true">▾</i>
            </button>
            {menu && (
              <ul className="hud-menu" role="listbox">
                {shots.map((s) => (
                  <li key={s.id}>
                    <button
                      role="option"
                      aria-selected={s.id === shotId}
                      className={s.id === shotId ? 'on' : ''}
                      onClick={() => {
                        onShot(s.id);
                        setMenu(false);
                      }}
                    >
                      {s.label}
                    </button>
                  </li>
                ))}
              </ul>
            )}
          </div>
          <button className="cut solid hud-film" onClick={startTourFilm} title="Watch the presentation film">
            ▶ Film
          </button>
        </div>
      </div>

      <button className={`cut hud-tab ${synthOpen ? 'on' : ''}`} onClick={onToggleSynth} title="Music synth">
        <kbd>TAB</kbd>
        <span>Synth</span>
      </button>
    </>
  );
}
