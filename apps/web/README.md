# NULLFUNK NF-01 — Web App: Presentation + Live Synth (`apps/web`)

Interactive Three.js / React Three Fiber simulation of the **NULLFUNK NF-01** hardware radio-synth, powered by the real Rust audio engine and station brain compiled to WebAssembly (`packages/wasm-pkg/nullfunk_wasm_bg.wasm`, 708 KB).

<p align="center">
  <img src="../../assets/screenshots/web-nf01-explore.png" alt="NF-01 explore mode: device, presenters, tiled studio floor, glass HUD" width="760" />
</p>

| Synth overlay (TAB) |
|---|
| <img src="../../assets/screenshots/web-nf01-synth-overlay.png" alt="Music synth overlay toggled with TAB" width="760" /> |

---|---|
| <img src="../../assets/screenshots/web-3d-detail-op1.png" alt="Detail OP-1 Rig" width="370" /> | <img src="../../assets/screenshots/web-3d-detail-spectrum.png" alt="Detail Spectrum VFD Cyan" width="370" /> |

---

## What it is

The **presentation is the app**. It opens on the narrated product film (Victor &
Imanol hologram presenters, subtitles, JSON / partner overlays). *Explore 3D*
hands over to the live NF-01 in a real-time-lit studio. The **music synth** is a
glass overlay, hidden by default, toggled with **TAB** (Esc closes). The Leva
debug panel appears only while it is open.

| Where | What |
|---|---|
| 3D device | **TUNE** (chrome knob) and **VOLUME** (black knob) with detent clicks; keys **1–6** are presets (Berlin techno, acid house, dub techno, synthwave, jazz, ambient). They press into their wells, click, and glow through the translucent caps. |
| Screen | The shared `@nullfunk/screen` layouts (Wireframe, OP-1 Rig, Spectrum, Topo Scan, Phosphor), re-composed for the NF-01's 3:2 screen by `drawScreen32`, fed live by the Rust engine |
| Synth overlay (TAB) | 28-genre bank with family filter, 7 DSP faders, screen mode + palette, play / rec, model status, and the field-log prompt for the AI DJ |
| HUD | station / live dot (click to pause), camera presets, ▶ Film |

Film callouts are part of the 3D scene, not screen overlays (`src/scene/Callouts.tsx`),
in the style of the product render: hairline dimension lines on the floor (300 / 256 /
61 mm) that open the film and then go away (and draw on for a few seconds when you
start exploring), orange leaders from the knobs to the DjDirective
JSON typed flat on the floor (lines 04–05), and the partners set flat in front of the
device (line 07). They follow the film clock, so they stay in sync when seeking. The
device also performs: keys 1–6 press and light up over the opening macro, TUNE sweeps
the dial during "turn the dial" (the live screen follows), and the JSON beat tunes to
its downtempo station. Subtitles are flat over a soft gradient, with words lighting up
as they are spoken (timing estimated from the clip durations). The launch, intro and outro
slates use the V0 stroke logo, "plot & hold" (`src/film/LaunchLogo.tsx`): the strokes draw
in once and stay, NF-01 eases to the signal-orange accent; buttons are square with a cut
top-right corner. Logo alternatives explored: `public/brand/logo-alternatives.html`. Fonts for
3D text: IBM Plex Sans / Mono (OFL, `public/fonts/`).

Dev: `__nf01.seek(seconds)` / `__nf01.lineStart('04')` in the console jump around the film.

Audio: the film plays its narration and demo track while the Rust synth runs
**muted**, so the screen stays live; leaving the film unmutes it. The engine is
`NullfunkWasm` in an `AudioWorklet` (`src/audio/wasmAudioEngine.ts`). AI
directives come from `@nullfunk/inference` (`llama-server` through `/api/llm`),
with the engine's offline director as a fallback.

## Layout

```
src/
├── App.tsx                 ← shell: stage, film or explore HUD, synth overlay, TAB
├── scene/                  ← 3D: Viewer (studio lights), Radio (NF-01 + controls), Hologram,
│                             CameraRig, Effects, ViewTransform, sceneData(.json), extraShots
├── film/                   ← tour.ts (timeline, camera moves), TourAudio, Narration, CommercialOverlays
├── synth/                  ← SynthOverlay (TAB), useRadioUi (store → UI state, DSP macro specs)
├── ui/ExploreHud.tsx       ← floating glass pills
├── audio/                  ← wasmAudioEngine (Rust/WASM + inference), sounds (clicks)
└── styles/                 ← app.css (presentation look + tokens), synth.css
public/
├── scene/nf01_scene.glb · nf01_studio.hdr · view_transform_lut.*  ← from labs/3d-model/nf01/export_viewer.py
├── models/ (presenters) · audio/ (narration, sfx, demo track) · sounds/ (clicks)
├── reference/nf01_*.png    ← Cycles renders (Debug → View → compare)
└── wasm/ · worklet/ · samples/TimGM6mb.sf2 · fonts/Orbitron.ttf
```

The 3D scene and the film are developed in `labs/3d-viewer` (mock radio store)
and ported here, where they are wired to the real engine.

---

## Run Locally

```bash
# Optional: start local Vulkan/CPU llama-server for ~1.9s AI DJ steering
llama-server -m ../../distil/nullfunk-dj-q4km.gguf --jinja --host 127.0.0.1 --port 8080 \
  --reasoning off -t 4 -c 2048

# Start Vite dev server (proxies /api/llm -> http://127.0.0.1:8080)
cd apps/web
npm install
npm run dev
```

Without `llama-server`, the app automatically runs 100% offline via `nullfunk-wasm`'s built-in `radio-director` engine (`WASM OFFLINE`).

```bash
# Production typecheck + bundle
npm run build
```
