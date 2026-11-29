import { useEffect, useState } from 'react';
import { LaunchLogo } from './LaunchLogo';
import { TvTower } from './TvTower';
import { useProgress } from '@react-three/drei';
import {
  DEMO_PRESET_1,
  DEMO_PRESET_2,
  DEMO_PRESET_2_PROMPT_SECS,
  IS_RENDER_MODE,
  lineAt,
  NARRATION,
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
  type DemoPresetPair,
} from './tour';

interface JsonRow {
  key?: string;
  val: string;
  highlight?: boolean;
}

function buildJsonLines(preset: DemoPresetPair, highlightKeys: Set<string>): JsonRow[] {
  const d = preset.directive;
  const shortLog = d.dj_log.length > 52 ? `${d.dj_log.slice(0, 49)}...` : d.dj_log;
  const muted = d.muted_roles.length ? `[${d.muted_roles.map((r) => `"${r}"`).join(', ')}]` : '[]';
  const rows: JsonRow[] = [
    { val: '{' },
    { key: 'station_name', val: `"${d.station_name}",` },
    { key: 'genre', val: `"${d.genre}",` },
    { key: 'bpm', val: `${d.bpm},` },
    { key: 'key', val: `"${d.key}",` },
    { key: 'energy', val: `${d.energy.toFixed(2)},` },
    { key: 'mutation_rate', val: `${d.mutation_rate.toFixed(2)},` },
    { key: 'filter_mode', val: `"${d.filter_mode}",` },
    { key: 'filter_cutoff', val: `${d.filter_cutoff.toFixed(1)},` },
    { key: 'filter_resonance', val: `${d.filter_resonance.toFixed(2)},` },
    { key: 'radio_static', val: `${d.radio_static.toFixed(2)},` },
    { key: 'tape_wear', val: `${d.tape_wear.toFixed(2)},` },
    { key: 'delay_mix', val: `${d.delay_mix.toFixed(2)},` },
    { key: 'reverb_mix', val: `${d.reverb_mix.toFixed(2)},` },
    { key: 'transition_bars', val: `${d.transition_bars},` },
    { key: 'muted_roles', val: `${muted},` },
    { key: 'dj_log', val: `"${shortLog}"` },
    { val: '}' },
  ];
  return rows.map((r) => (r.key && highlightKeys.has(r.key) ? { ...r, highlight: true } : r));
}

const PRESET_1_JSON_LINES = buildJsonLines(
  DEMO_PRESET_1,
  new Set(['genre', 'bpm', 'key', 'reverb_mix', 'muted_roles']),
);

const PRESET_2_JSON_LINES = buildJsonLines(
  DEMO_PRESET_2,
  new Set(['genre', 'bpm', 'key', 'energy', 'filter_resonance']),
);

const PARTNERS = [
  { name: 'GOOGLE DEEPMIND', role: 'Built with Gemini & Antigravity + 3,500-Row Teacher Set', accent: '#8ab4ff' },
  { name: 'DISTIL LABS', role: 'Offline 378 MB Qwen3-0.6B v3 & LFM2.5-1.2B SLMs', accent: '#5ef2ff' },
  { name: 'TAVILY', role: '28-Genre & Microtonal Music Theory Research', accent: '#7ff0b8' },
  { name: 'AIKIDO', role: 'SAST, Dependency CVE & Secret Security Audit', accent: '#ff8da1' },
];

const DIAL_STEPS = [
  { label: 'Preset 1 · Berlin Techno', detail: '132 BPM · ZDF Ladder + 909 Kit' },
  { label: 'Preset 2 · Acid House 303', detail: '126 BPM · Resonant Filter Sweep' },
  { label: 'Preset 5 · Smoke Jazz', detail: '116 BPM · SoundFont2 Rhodes + Walking Bass' },
];

function fmtClock(sec: number): string {
  const s = Math.max(0, Math.floor(sec));
  const mm = String(Math.floor(s / 60)).padStart(2, '0');
  const ss = String(s % 60).padStart(2, '0');
  return `${mm}:${ss}`;
}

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

  // Launch screen before user clicks to unlock Web Audio + Chatterbox narration
  if (!started) {
    return (
      <div className="film-launch">
        <div className="film-launch-inner">
          <LaunchLogo className="film-logo" />
          <p className="film-tagline">The airwaves are dead. The radio plays on.</p>
          <div className="film-launch-actions">
            <button className="film-play-btn" onClick={startTourFilm} disabled={!sceneReady}>
              {sceneReady ? '▶ Play film' : `${Math.round(loadProgress)}%`}
            </button>
            <button className="film-ghost-btn" onClick={() => setTourActive(false)}>
              Explore
            </button>
          </div>
        </div>
        <div className="film-kicker">
          <TvTower />
          <span>TECHNO-OLIGARCHS · BIG BERLIN HACK 2026</span>
        </div>
      </div>
    );
  }

  // Progressive typing + JSON overlay state for Offline Presets 01 & 02 (zero live LLM required)
  const isPreset1Json = line.overlay === 'json-preset-1';
  const isPreset2Beat = line.overlay === 'json-preset-2';
  const isPreset2Prompt = isPreset2Beat && tickState.local < DEMO_PRESET_2_PROMPT_SECS;
  const isPreset2Json = isPreset2Beat && tickState.local >= DEMO_PRESET_2_PROMPT_SECS;

  const activeJsonPreset = isPreset1Json ? DEMO_PRESET_1 : isPreset2Json ? DEMO_PRESET_2 : null;
  const activeJsonLines = isPreset1Json ? PRESET_1_JSON_LINES : PRESET_2_JSON_LINES;
  const jsonElapsed = isPreset1Json
    ? tickState.local
    : isPreset2Json
      ? Math.max(0, tickState.local - DEMO_PRESET_2_PROMPT_SECS)
      : 0;
  const visibleJsonLines = activeJsonPreset
    ? Math.min(activeJsonLines.length, Math.max(1, Math.floor(jsonElapsed * 4.2)))
    : 0;

  const activeDialIdx = line.overlay === 'demo-live-dial' ? Math.min(2, Math.floor(tickState.local / 2.0)) : 0;

  const typedPrompt1 =
    line.overlay === 'demo-prompt'
      ? DEMO_PRESET_1.input.slice(0, Math.max(1, Math.floor(Math.max(0, tickState.local - 1.8) * 9)))
      : '';
  const typedPrompt2 = isPreset2Prompt
    ? DEMO_PRESET_2.input.slice(0, Math.max(1, Math.floor(tickState.local * 20)))
    : '';

  return (
    <>
      {/* Subtle cinema letterbox hairline & floating minimal HUD */}
      <div className="cinema-hud">
        <div className="cinema-brand">
          <span className="cinema-dot" />
          <strong>NF-01</strong>
          <span>{line.act ?? line.id.toUpperCase()}</span>
          <span className="cinema-time">
            {fmtClock(tickState.now)} / {fmtClock(TOUR_SECS)}
          </span>
        </div>
        {!IS_RENDER_MODE && (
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
        )}
      </div>

      {/* Intro Title Card */}
      {line.overlay === 'intro' && (
        <div className="intro-card" style={{ opacity: Math.max(0, 1 - Math.max(0, tickState.local - 2.8) / 1.1) }}>
          <div className="intro-kicker">OFFLINE AUTONOMOUS RADIO-SYNTH · BIG BERLIN HACK 2026</div>
          <LaunchLogo className="film-logo" />
          <div className="intro-rule" />
          <div className="intro-sub">The airwaves are dead. The radio plays on.</div>
        </div>
      )}

      {/* Act I — The Why Callouts */}
      {(line.overlay === 'why' || line.overlay === 'why-thesis') && (
        <aside className="demo-callout" aria-label="The Why">
          <div className="demo-callout-kicker">
            {line.overlay === 'why' ? '01 · THE WHY' : '01 · ARCHITECTURE SPLIT'}
          </div>
          <div className="demo-callout-title">
            {line.overlay === 'why' ? 'Zero Signal. Endless Radio.' : 'Tiny DJ SLM + Pure Rust DSP'}
          </div>
          <p className="demo-callout-body">
            {line.overlay === 'why'
              ? 'A standalone hardware radio-synth that composes never-repeating music offline across 28 genres.'
              : 'Instead of streaming cloud audio or slow raw MIDI loops, a ~118-token JSON directive steers a deterministic Rust synth.'}
          </p>
        </aside>
      )}

      {/* Act II — Live Demo Dial Intro & Live Unmuted Sweep */}
      {(line.overlay === 'demo-dial' || line.overlay === 'demo-live-dial') && (
        <aside className="demo-callout live" aria-label="Live Procedural Synth Demo">
          <div className="demo-callout-head">
            <span className="demo-callout-kicker">
              {line.overlay === 'demo-live-dial' ? 'LIVE DEMO · AUDIO UNMUTED' : '02 · THE WHAT'}
            </span>
            <span className="json-status">
              <span className="eq-bars" aria-hidden="true">
                <i />
                <i />
                <i />
              </span>
              WASM RUST SYNTH
            </span>
          </div>
          <div className="demo-callout-title">28 Genres · 100% Procedural Audio</div>
          {line.overlay === 'demo-live-dial' ? (
            <div className="demo-steps">
              {DIAL_STEPS.map((st, idx) => (
                <div key={st.label} className={`demo-step ${idx === activeDialIdx ? 'active' : ''}`}>
                  <strong>{st.label}</strong>
                  <span>{st.detail}</span>
                </div>
              ))}
            </div>
          ) : (
            <p className="demo-callout-body">
              SoundFont2 acoustic instruments, 24 dB ZDF ladder filter, RE-201 tape delay, and Dattorro plate reverb compiled to 708 KB WASM.
            </p>
          )}
        </aside>
      )}

      {/* Act II — Synesthetic Prompt Typing (Offline Preset 01 & 02) */}
      {(line.overlay === 'demo-prompt' || isPreset2Prompt) && (
        <aside className="demo-callout" aria-label="Offline Mood Prompt">
          <div className="demo-callout-kicker">
            {isPreset2Prompt ? 'LIVE DEMO · OFFLINE PRESET 02 / 02' : 'LIVE DEMO · OFFLINE PRESET 01 / 02'}
          </div>
          <div className="demo-callout-title">
            {isPreset2Prompt ? 'Next Mood Prompt (No Live LLM)' : 'Type a Scene or Feeling'}
          </div>
          <div className="json-prompt">
            <span>PROMPT</span> &ldquo;{isPreset2Prompt ? typedPrompt2 : typedPrompt1}&rdquo;
          </div>
          <p className="demo-callout-body">
            {isPreset2Prompt
              ? 'Replaying prerecorded Qwen3-0.6B v3 pair 02 (assets/demo-presets/02_acid_reactor_303.json) — 100% offline.'
              : '100% offline — zero cloud or live LLM required. Replaying prerecorded pairs from assets/demo-presets/.'}
          </p>
        </aside>
      )}

      {/* Live JSON Generation Card (Offline Presets 01 & 02) */}
      {activeJsonPreset && (
        <aside className="json-card" aria-label={`Live DjDirective JSON Preset ${activeJsonPreset.index}`}>
          <div className="json-header">
            <span className="json-pill">
              OFFLINE PRESET {activeJsonPreset.index} · QWEN3-0.6B V3
            </span>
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
            <span>PROMPT</span> &ldquo;{activeJsonPreset.input}&rdquo;
          </div>
          <pre className="json-code">
            {activeJsonLines.slice(0, visibleJsonLines).map((row, idx) => (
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
          <div className="json-footer">{activeJsonPreset.footer}</div>
        </aside>
      )}

      {/* Act III — Unified Safe Rust Stack */}
      {line.overlay === 'stack' && (
        <aside className="demo-callout" aria-label="Unified Safe Rust Stack">
          <div className="demo-callout-kicker">03 · THE HOW · TECH STACK</div>
          <div className="demo-callout-title">One Pure Safe Rust Core</div>
          <div className="demo-steps">
            <div className="demo-step active">
              <strong>crates/audio-engine + radio-director</strong>
              <span>#![forbid(unsafe_code)] · Shared @nullfunk/screen OLED</span>
            </div>
            <div className="demo-step active">
              <strong>3 Targets from 1 Codebase</strong>
              <span>708 KB WebAssembly · Desktop GUI + MCP · Android arm64 JNI</span>
            </div>
          </div>
        </aside>
      )}

      {/* Act III — Google DeepMind + Distil Labs Spotlight */}
      {line.overlay === 'partners-ai' && (
        <aside className="demo-callout" aria-label="Google DeepMind and Distil Labs">
          <div className="demo-callout-kicker">03 · THE HOW · AI &amp; DISTILLATION</div>
          <div className="demo-callout-title">Google DeepMind + Distil Labs</div>
          <div className="demo-steps">
            <div className="demo-step active">
              <strong>Google DeepMind · Gemini &amp; Antigravity</strong>
              <span>Built end-to-end with Antigravity + 3,500-row Gemini teacher dataset</span>
            </div>
            <div className="demo-step active">
              <strong>Distil Labs · Offline SLM Fine-Tuning</strong>
              <span>378 MB Qwen3-0.6B v3 (2.8s CPU, 100% JSON) &amp; LFM2.5-1.2B (2.05s GPU)</span>
            </div>
          </div>
        </aside>
      )}

      {/* Partner Ecosystem Strip */}
      {line.overlay === 'partners' && (
        <section className="partners-overlay" aria-label="Hackathon Partners">
          <div className="partners-kicker">BUILT WITH BIG BERLIN HACK PARTNERS</div>
          <div className="partners-grid">
            {PARTNERS.map((p, idx) => (
              <div
                key={p.name}
                className="partner-card"
                style={{ animationDelay: `${idx * 0.12}s`, borderTopColor: p.accent }}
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

      {/* 100% Airplane Mode Targets */}
      {line.overlay === 'targets' && (
        <aside className="demo-callout" aria-label="Offline Deployment Targets">
          <div className="demo-callout-kicker">100% AIRPLANE MODE</div>
          <div className="demo-callout-title">Plays Anywhere, Zero Cloud</div>
          <div className="demo-steps">
            <div className="demo-step active">
              <strong>Web 3D Studio</strong>
              <span>WASM AudioWorklet + WebGPU ONNX / WASM fallback</span>
            </div>
            <div className="demo-step active">
              <strong>Android Pocket Hardware (Pixel)</strong>
              <span>16 KB-aligned Rust JNI + on-device llama.cpp GGUF</span>
            </div>
          </div>
        </aside>
      )}

      {/* Outro End Slate */}
      {line.overlay === 'outro' && (
        <div className="outro-card">
          <div className="outro-inner">
            <div className="intro-kicker">TEAM TECHNO-OLIGARCHS · BIG BERLIN HACK 2026</div>
            <LaunchLogo className="film-logo outro-logo" />
            <div className="intro-rule" />
            <div className="intro-sub">Pure Safe Rust · Distil Labs SLM · Built with Gemini &amp; Antigravity</div>
            <div className="film-launch-actions">
              <button className="film-play-btn" onClick={startTourFilm}>
                ↺ Replay 2-Min Demo
              </button>
              <button className="film-ghost-btn" onClick={() => setTourActive(false)}>
                Explore
              </button>
            </div>
          </div>
        </div>
      )}

    </>
  );
}
