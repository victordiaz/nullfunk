import { useCallback, useEffect, useState } from 'react';
import { Leva, useControls } from 'leva';
import { Viewer } from './scene/Viewer';
import { sceneData } from './scene/sceneData';
import { Narration } from './film/Narration';
import { TourAudio } from './film/TourAudio';
import { CommercialOverlays } from './film/CommercialOverlays';
import { setTourActive, useTourActive } from './film/tour';
import { ExploreHud } from './ui/ExploreHud';
import { SynthOverlay } from './synth/SynthOverlay';
import { wasmAudio } from './audio/wasmAudioEngine';

/**
 * NULLFUNK NF-01. The presentation is the app: the narrated film first, then the
 * explorable 3D device. The music synth (genres, faders, screen look, AI prompt)
 * is a glass overlay toggled with TAB, hidden by default.
 */
export default function App() {
  const [shotId, setShotId] = useState(sceneData.shots[0].id);
  const [synthOpen, setSynthOpen] = useState(false);
  const tourActive = useTourActive();
  const shot = sceneData.shots.find((s) => s.id === shotId) ?? sceneData.shots[0];
  const view = useControls('View', {
    depthOfField: { value: true, label: 'depth of field' },
    glow: { value: true, label: 'display glow' },
    compare: { value: 0, min: 0, max: 1, step: 0.01, label: 'compare Cycles' },
  });

  // boot the Rust/WASM engine + inference probes (audio starts on the first click)
  useEffect(() => {
    void wasmAudio.init();
  }, []);

  const toggleSynth = useCallback(() => setSynthOpen((v) => !v), []);

  // TAB toggles the synth (outside the film); Escape closes it
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Tab' && !e.altKey && !e.metaKey && !e.ctrlKey) {
        if (tourActive) return;
        e.preventDefault();
        setSynthOpen((v) => !v);
      } else if (e.key === 'Escape') {
        setSynthOpen(false);
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [tourActive]);

  useEffect(() => {
    if (tourActive) setSynthOpen(false);
  }, [tourActive]);

  return (
    <div className={`app ${tourActive ? 'cinema-mode' : ''}`}>
      {/* debug panel only alongside the synth overlay (TAB) */}
      <Leva hidden={tourActive || !synthOpen} titleBar={{ title: 'Debug', position: { x: 0, y: 58 } }} collapsed />
      <TourAudio />

      <main className="stage">
        <Viewer shot={shot} depthOfField={view.depthOfField} glow={view.glow} tourActive={tourActive} />
        {tourActive ? (
          <>
            <CommercialOverlays />
            <Narration />
          </>
        ) : (
          <ExploreHud
            shots={sceneData.shots}
            shotId={shot.id}
            onShot={(id) => {
              setTourActive(false);
              setShotId(id);
            }}
            synthOpen={synthOpen}
            onToggleSynth={toggleSynth}
          />
        )}
        {!tourActive && shot.reference && view.compare > 0 && (
          <img className="reference" src={`${import.meta.env.BASE_URL}${shot.reference}`} style={{ opacity: view.compare }} alt="" />
        )}
        <SynthOverlay open={synthOpen && !tourActive} onClose={() => setSynthOpen(false)} />
      </main>
    </div>
  );
}
