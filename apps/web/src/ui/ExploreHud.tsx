import { useSyncExternalStore } from 'react';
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

/** Floating glass HUD for explore mode: station, camera presets, film, synth (TAB). */
export function ExploreHud({ shots, shotId, onShot, synthOpen, onToggleSynth }: ExploreHudProps) {
  const station = useSyncExternalStore(radio.subscribe, () => `${radio.snapshot.frequency_mhz.toFixed(1)} · ${radio.snapshot.station_name}`);
  const audio = useSyncExternalStore(wasmAudio.subscribe, wasmAudio.getState);
  const live = audio.phase === 'running';

  return (
    <>
      <div className="hud-top">
        <button
          className="hud-pill hud-brand"
          onClick={() => (live ? wasmAudio.pause() : void wasmAudio.unlockAndPlay())}
          title={live ? 'Live synth · click to pause' : 'Click to start the synth'}
        >
          <span className={`hud-dot ${live ? 'live' : ''}`} />
          <strong>NF-01</strong>
          <span>{station}</span>
        </button>

        <nav className="hud-pill hud-shots" aria-label="Camera">
          {shots.map((s) => (
            <button key={s.id} className={s.id === shotId ? 'on' : ''} onClick={() => onShot(s.id)}>
              {s.label}
            </button>
          ))}
          <button className="hud-film" onClick={startTourFilm} title="Watch the presentation film">
            ▶ Film
          </button>
        </nav>
      </div>

      <button className={`hud-pill hud-tab ${synthOpen ? 'on' : ''}`} onClick={onToggleSynth} title="Music synth">
        <kbd>TAB</kbd>
        <span>Synth</span>
      </button>
    </>
  );
}
