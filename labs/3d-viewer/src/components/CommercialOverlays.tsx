import { useEffect, useState } from 'react';
import { useProgress } from '@react-three/drei';
import {
  lineAt,
  NARRATION,
  seekTourTo,
  setTourActive,
  startTourFilm,
  toggleTourMute,
  toggleTourPause,
  tour,
  TOUR_SECS,
  useSceneReady,
  useTourMuted,
  useTourPaused,
  useTourStarted,
} from '../tour';

const DEMO_JSON_LINES: { key?: string; val: string; highlight?: boolean }[] = [
  { val: '{' },
  { key: 'station_name', val: '"BRINE & MOSS RELAY",' },
  { key: 'genre', val: '"downtempo",', highlight: true },
  { key: 'bpm', val: '86,', highlight: true },
  { key: 'key', val: '"G minor",', highlight: true },
  { key: 'energy', val: '0.44,' },
  { key: 'mutation_rate', val: '0.32,' },
  { key: 'filter_mode', val: '"low_pass",' },
  { key: 'filter_cutoff', val: '2400.0,', highlight: true },
  { key: 'filter_resonance', val: '0.28,' },
  { key: 'radio_static', val: '0.14,' },
  { key: 'tape_wear', val: '0.26,' },
  { key: 'delay_mix', val: '0.42,' },
  { key: 'reverb_mix', val: '0.48,' },
  { key: 'transition_bars', val: '4,' },
  { key: 'muted_roles', val: '["arp"],' },
  { key: 'dj_log', val: '"Ash rain tastes like salt on the roof tonight."' },
  { val: '}' },
];

const PARTNERS = [
  { name: 'DISTIL LABS', role: 'On-Device 1.2B DJ SLM · 96.2%', accent: '#5ef2ff' },
  { name: 'GOOGLE DEEPMIND', role: 'Gemini Teacher Dataset (28 Genres)', accent: '#8ab4ff' },
  { name: 'TAVILY', role: 'Live Music Theory Research', accent: '#7ff0b8' },
  { name: 'F13 ESPRESSO', role: 'Generative Vector Visuals', accent: '#ffc278' },
  { name: 'AIKIDO', role: 'Schema & Security Audit', accent: '#ff8da1' },
];

export function CommercialOverlays() {
  const started = useTourStarted();
  const sceneReady = useSceneReady();
  const { progress: loadProgress } = useProgress();
  const paused = useTourPaused();
  const muted = useTourMuted();
  const [tickState, setTickState] = useState({ index: 0, local: 0, now: 0 });

  useEffect(() => {
    let raf = 0;
    const loop = () => {
      const { index, local } = lineAt(tour.now);
      setTickState({ index, local, now: tour.now });
      raf = requestAnimationFrame(loop);
    };
    raf = requestAnimationFrame(loop);
    return () => cancelAnimationFrame(raf);
  }, []);

  const line = NARRATION[tickState.index] ?? NARRATION[0];
  const progress = Math.min(1, tickState.now / TOUR_SECS);

  // Launch screen before user clicks to unlock Web Audio + Chatterbox narration
  if (!started) {
    return (
      <div className="film-launch">
        <div className="film-launch-inner">
          <div className="film-kicker">TECHNO-OLIGARCHS · BIG BERLIN HACK 2026</div>
          <h1 className="film-title">
            NULLFUNK <span>NF-01</span>
          </h1>
          <p className="film-tagline">The airwaves are dead. The radio plays on.</p>
          <div className="film-launch-actions">
            <button className="film-play-btn" onClick={startTourFilm} disabled={!sceneReady}>
              {sceneReady ? '▶ Watch Presentation' : `Loading studio… ${Math.round(loadProgress)}%`}
            </button>
            <button className="film-ghost-btn" onClick={() => setTourActive(false)}>
              Explore 3D Radio
            </button>
          </div>
          <div className="film-meta">Narrated by Victor &amp; Imanol (Chatterbox) · Live Rust Audio Engine Demo</div>
        </div>
      </div>
    );
  }

  // How many lines of the JSON directive to reveal progressively across beats 04 & 05
  const isJson = line.overlay === 'json';
  const jsonElapsed = line.id === '04' ? tickState.local : line.id === '05' ? 10.5 + tickState.local : 0;
  const visibleJsonLines = isJson ? Math.min(DEMO_JSON_LINES.length, Math.max(1, Math.floor(jsonElapsed * 2.6))) : 0;

  return (
    <>
      {/* Subtle cinema letterbox hairline & floating minimal HUD */}
      <div className="cinema-hud">
        <div className="cinema-brand">
          <span className="cinema-dot" />
          <strong>NF-01</strong>
          <span>{line.id === 'intro' ? 'INTRO' : line.id === 'outro' ? 'OUTRO' : `0${tickState.index} / 09`}</span>
        </div>
        <div className="cinema-controls">
          <button onClick={toggleTourPause} title={paused ? 'Resume' : 'Pause'}>
            {paused ? '▶' : '❚❚'}
          </button>
          <button onClick={startTourFilm} title="Restart film">
            ↺
          </button>
          <button onClick={toggleTourMute} title={muted ? 'Unmute' : 'Mute'}>
            {muted ? '🔇' : '🔊'}
          </button>
          <button className="cinema-exit" onClick={() => setTourActive(false)}>
            Explore 3D
          </button>
        </div>
      </div>

      {/* Intro Title Card */}
      {line.overlay === 'intro' && (
        <div className="intro-card" style={{ opacity: Math.max(0, 1 - Math.max(0, tickState.local - 3.2) / 1.2) }}>
          <div className="intro-kicker">OFFLINE AUTONOMOUS RADIO-SYNTH</div>
          <div className="intro-wordmark">
            NULLFUNK <span>NF-01</span>
          </div>
          <div className="intro-rule" />
          <div className="intro-sub">The airwaves are dead. The radio plays on.</div>
        </div>
      )}

      {/* Live JSON Generation Card (Beats 04 & 05) */}
      {isJson && (
        <aside className="json-card" aria-label="Live DjDirective JSON">
          <div className="json-header">
            <span className="json-pill">DISTIL LABS · LFM2.5-1.2B · 96.2%</span>
            <span className="json-status">
              <span className="eq-bars" aria-hidden="true">
                <i />
                <i />
                <i />
              </span>
              OFFLINE AUDIO LIVE
            </span>
          </div>
          <div className="json-prompt">
            <span>PROMPT</span> &ldquo;salty green&rdquo;
          </div>
          <pre className="json-code">
            {DEMO_JSON_LINES.slice(0, visibleJsonLines).map((row, idx) => (
              <div key={idx} className={row.highlight ? 'json-row hi' : 'json-row'}>
                {row.key ? (
                  <>
                    <span className="jk">  &quot;{row.key}&quot;</span>
                    <span className="jp">: </span>
                    <span className="jv">{row.val}</span>
                  </>
                ) : (
                  <span className="jp">{row.val}</span>
                )}
              </div>
            ))}
          </pre>
          <div className="json-footer">16-field DjDirective · Rust schema clamped · 0 ms cloud latency</div>
        </aside>
      )}

      {/* Partner Ecosystem Strip (Beat 07) */}
      {line.overlay === 'partners' && (
        <section className="partners-overlay" aria-label="Hackathon Partners">
          <div className="partners-kicker">BUILT WITH BIG BERLIN HACK PARTNERS</div>
          <div className="partners-grid">
            {PARTNERS.map((p, idx) => (
              <div
                key={p.name}
                className="partner-card"
                style={{ animationDelay: `${idx * 0.14}s`, borderTopColor: p.accent }}
              >
                <div className="partner-name" style={{ color: p.accent }}>
                  {p.name}
                </div>
                <div className="partner-role">{p.role}</div>
              </div>
            ))}
          </div>
        </section>
      )}

      {/* Outro End Slate */}
      {line.overlay === 'outro' && (
        <div className="outro-card">
          <div className="outro-inner">
            <div className="intro-kicker">TEAM TECHNO-OLIGARCHS · BIG BERLIN HACK 2026</div>
            <div className="intro-wordmark">
              NULLFUNK <span>NF-01</span>
            </div>
            <div className="intro-rule" />
            <div className="intro-sub">Pure Safe Rust · Local Distil Labs SLM · 100% Offline</div>
            <div className="film-launch-actions">
              <button className="film-play-btn" onClick={startTourFilm}>
                ↺ Replay Film
              </button>
              <button className="film-ghost-btn" onClick={() => setTourActive(false)}>
                Explore 3D Radio
              </button>
            </div>
          </div>
        </div>
      )}

      {/* Ultra-thin clickable timeline bar at the very bottom */}
      <div
        className="cinema-scrubber"
        onClick={(e) => {
          const rect = e.currentTarget.getBoundingClientRect();
          const frac = (e.clientX - rect.left) / rect.width;
          seekTourTo(frac * TOUR_SECS);
        }}
        title="Click to seek timeline"
      >
        <div className="cinema-scrubber-fill" style={{ transform: `scaleX(${progress})` }} />
      </div>
    </>
  );
}
