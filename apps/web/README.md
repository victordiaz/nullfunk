# NULLFUNK NF-01 — 3D Web Hardware Simulation (`apps/web`)

Interactive Three.js / React Three Fiber simulation of the **NULLFUNK NF-01** hardware radio-synth, powered by the real Rust audio engine and station brain compiled to WebAssembly (`packages/wasm-pkg/nullfunk_wasm_bg.wasm`, 708 KB).

<p align="center">
  <img src="../../assets/screenshots/web-3d-wireframe.png" alt="NULLFUNK NF-01 3D Web Simulation — Wireframe Mode" width="760" />
</p>

| Detail — `OP-1 Rig` (Amber) | Detail — `Spectrum` (VFD Cyan) |
|---|---|
| <img src="../../assets/screenshots/web-3d-detail-op1.png" alt="Detail OP-1 Rig" width="370" /> | <img src="../../assets/screenshots/web-3d-detail-spectrum.png" alt="Detail Spectrum VFD Cyan" width="370" /> |

---

## Key Features

- **Real WASM Audio Engine (`src/audio/wasmAudioEngine.ts`):** Runs `NullfunkWasm` off the main thread via an `AudioWorklet` stereo ring buffer (`public/worklet/nullfunk-processor.js`, with `ScriptProcessorNode` fallback) and streams `TimGM6mb.sf2` asynchronously for acoustic SoundFont2 instruments.
- **Shared `@nullfunk/screen` 2048×448 OLED Display:** Drawn every frame onto `Radio_LiveScreen` (`THREE.CanvasTexture`) with 5 real audio-reactive modes (**`Wireframe`**, **`OP-1 Rig`**, **`Spectrum`**, **`Topo Scan`**, **`Phosphor`**) and 6 NF-01 palettes.
- **Two-Way 3D Hardware Controls:** Dragging/scrolling the 6 physical 3D knobs or clicking `+`/`−`/`Play`/`Stop`/`Rec` drives `NullfunkWasm` directly in real time.
- **NF-01 Control Console:** Collapsible console with all 28 genres (dropdown + family filters + pills), 7 live DSP macro sliders (`ENERGY`, `STATIC`, `TAPE`, `RAIN`, `REVERB`, `DELAY`, `CUTOFF`), visual mode & palette switchers, and the **Survivor Field Log** DJ prompt bar.
- **Live AI Model Telemetry:** Displays live `loading` / `thinking` / `applying` / `ready` / `fallback` state with animated activity indicators and latency on both the 3D OLED screen and the Web GUI header.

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
