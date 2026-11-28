import { useState } from 'react';
import { Leva } from 'leva';
import { Viewer } from './components/Viewer';
import { Narration } from './components/Narration';
import { sceneData } from './sceneData';
import { setTourActive, useTourActive } from './tour';

const { width, height } = sceneData.render;

export default function App() {
  const [shotId, setShotId] = useState(sceneData.shots[0].id);
  const [depthOfField, setDepthOfField] = useState(true);
  const [glow, setGlow] = useState(false);
  const [compare, setCompare] = useState(0);
  const shot = sceneData.shots.find((s) => s.id === shotId) ?? sceneData.shots[0];
  const tourActive = useTourActive();

  return (
    <div className="app">
      {/* debug panel (leva): display layouts, hologram, radio mock generator */}
      <Leva titleBar={{ title: 'Debug', position: { x: 0, y: 52 } }} collapsed />
      <header className="bar">
        <div className="title">
          <strong>NF-01</strong> <span>3D viewer · baked Cycles lighting</span>
        </div>
        <nav className="shots">
          <button
            className={`tour ${tourActive ? 'active' : ''}`}
            onClick={() => setTourActive(true)}
            title="Narrated tour: Victor and Imanol explain the NF-01 (restarts from the beginning)"
          >
            ▶ Tour
          </button>
          {sceneData.shots.map((s) => (
            <button
              key={s.id}
              className={!tourActive && s.id === shot.id ? 'active' : ''}
              onClick={() => {
                setTourActive(false);
                setShotId(s.id);
              }}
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
          <Viewer shot={shot} depthOfField={depthOfField} glow={glow} tourActive={tourActive} />
          {tourActive && <Narration />}
          {!tourActive && shot.reference && compare > 0 && (
            <img className="reference" src={`${import.meta.env.BASE_URL}${shot.reference}`} style={{ opacity: compare }} alt="Cycles render" />
          )}
        </div>
      </main>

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
        <span className="hint">Drag knobs or scroll over them · click + / − to seek · drag elsewhere to orbit</span>
      </footer>
    </div>
  );
}
