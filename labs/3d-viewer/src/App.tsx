import { useState } from 'react';
import { Leva } from 'leva';
import { Viewer } from './components/Viewer';
import { Narration } from './components/Narration';
import { TourAudio } from './components/TourAudio';
import { CommercialOverlays } from './components/CommercialOverlays';
import { sceneData } from './sceneData';
import { setTourActive, startTourFilm, useTourActive } from './tour';

const { width, height } = sceneData.render;

export default function App() {
  const [shotId, setShotId] = useState(sceneData.shots[0].id);
  const [depthOfField, setDepthOfField] = useState(true);
  const [glow, setGlow] = useState(true);
  const [compare, setCompare] = useState(0);
  const shot = sceneData.shots.find((s) => s.id === shotId) ?? sceneData.shots[0];
  const tourActive = useTourActive();

  return (
    <div className={`app ${tourActive ? 'cinema-mode' : ''}`}>
      {/* Debug panel hidden during the commercial film, available in Explore 3D mode */}
      <Leva hidden={tourActive} titleBar={{ title: 'Debug', position: { x: 0, y: 52 } }} collapsed />
      <TourAudio />

      {!tourActive && (
        <header className="bar">
          <div className="title">
            <strong>NF-01</strong> <span>3D Studio · NULLFUNK</span>
          </div>
          <nav className="shots">
            <button
              className="tour"
              onClick={startTourFilm}
              title="Watch the NULLFUNK NF-01 narrated product presentation"
            >
              ▶ Watch Film
            </button>
            {sceneData.shots.map((s) => (
              <button
                key={s.id}
                className={s.id === shot.id ? 'active' : ''}
                onClick={() => {
                  setTourActive(false);
                  setShotId(s.id);
                }}
                title={s.reference ? 'Same framing as the Cycles reference render' : undefined}
              >
                {s.label}
              </button>
            ))}
          </nav>
        </header>
      )}

      <main className="stage-wrap">
        <div className="stage" style={tourActive ? undefined : { aspectRatio: `${width} / ${height}` }}>
          <Viewer shot={shot} depthOfField={depthOfField} glow={glow} tourActive={tourActive} />
          {tourActive && <CommercialOverlays />}
          {tourActive && <Narration />}
          {!tourActive && shot.reference && compare > 0 && (
            <img className="reference" src={`${import.meta.env.BASE_URL}${shot.reference}`} style={{ opacity: compare }} alt="Cycles render" />
          )}
        </div>
      </main>

      {!tourActive && (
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
          <span className="hint">Drag the TUNE / VOLUME knobs or scroll over them · press keys 1–6 for station presets · drag elsewhere to orbit</span>
        </footer>
      )}
    </div>
  );
}
