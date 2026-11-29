<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/nullfunk-logo.svg" />
  <source media="(prefers-color-scheme: light)" srcset="assets/nullfunk-logo-light.svg" />
  <img src="assets/nullfunk-logo.svg" alt="NULLFUNK NF-01" width="400" />
</picture>

<p>
  <strong><em>"The airwaves are dead. The radio plays on."</em></strong><br />
  A 100% offline, post-apocalyptic autonomous radio-synth in pure safe Rust — steered in real time by fine-tuned edge Small Language Models across <strong>3D Web</strong>, <strong>Desktop</strong>, and <strong>Android</strong>.
</p>

<p>
  <a href="https://nullfunk.pixeletes.com"><strong>▶ Try the live 3D studio: nullfunk.pixeletes.com</strong></a>
</p>

<p>
  <a href="https://nullfunk.pixeletes.com"><img src="https://img.shields.io/badge/Live_Demo-nullfunk.pixeletes.com-f2efe9?style=for-the-badge&labelColor=08090a" alt="Live demo" /></a>
  <a href="https://huggingface.co/imanolgo/nullfunk-dj-v3-qwen3-0.6b"><img src="https://img.shields.io/badge/HuggingFace-v3_ONNX_+_GGUF-ffd21e?style=for-the-badge&logo=huggingface&logoColor=000" alt="Hugging Face Model" /></a>
  <img src="https://img.shields.io/badge/Rust-forbid(unsafe__code)-dea584?style=for-the-badge&logo=rust&logoColor=000" alt="Pure Safe Rust" />
  <img src="https://img.shields.io/badge/Offline-100%25_Airplane_Mode-22c55e?style=for-the-badge" alt="100% Offline" />
  <img src="https://img.shields.io/badge/Targets-Web_3D_%C2%B7_Desktop_%C2%B7_Android-0ea5e9?style=for-the-badge" alt="Web 3D, Desktop, Android" />
  <img src="https://img.shields.io/badge/BIG_BERLIN_HACK-Nov_28%E2%80%9329,_2026-ff5500?style=for-the-badge" alt="BIG BERLIN HACK 2026" />
</p>

<p>
  <strong>Team <code>techno-oligarchs</code></strong> · <a href="https://github.com/victordiaz">Victor Diaz</a> &amp; <a href="https://github.com/ImanolGo">Imanol Gomez</a><br />
  <strong>Main Track:</strong> Distil Labs — <em>Going Offline</em> &nbsp;·&nbsp; <strong>Side Challenges:</strong> Gemini · Tavily · Aikido
</p>

<p>
  <a href="#visual-showcase--one-rust-core-three-live-surfaces"><strong>Showcase</strong></a> &nbsp;·&nbsp;
  <a href="#industrial-design--blender-52-cycles-renders"><strong>Hardware Design</strong></a> &nbsp;·&nbsp;
  <a href="#the-why--motivation"><strong>The Why</strong></a> &nbsp;·&nbsp;
  <a href="#quickstart--play-in-60-seconds"><strong>Quickstart</strong></a> &nbsp;·&nbsp;
  <a href="#architecture--dsp-pipeline"><strong>Architecture</strong></a> &nbsp;·&nbsp;
  <a href="#offline-slm-benchmarks"><strong>Benchmarks</strong></a> &nbsp;·&nbsp;
  <a href="#repository-map"><strong>Repo Map</strong></a>
</p>

<br />

<a href="https://www.loom.com/share/e87fbd0a271948d79fec520a4c91cf58">
  <img src="assets/screenshots/web-film-hero.png" alt="NULLFUNK NF-01 3D Web Hardware Simulation &amp; Narrated Product Film" width="100%" />
</a>

<sub><strong>NF-01 Studio Simulation &amp; Narrated 3D Film (<code>apps/web</code>):</strong> Brushed gunmetal wedge, 3:2 glass OLED driven by live Rust WebAssembly audio, tactile TUNE/VOLUME knobs, backlit preset keys 1–6, and holographic presenters. <a href="https://www.loom.com/share/e87fbd0a271948d79fec520a4c91cf58"><strong>▶ Watch the 2-minute live web demo on Loom</strong></a>.</sub>

<br /><br />

<table>
  <tr>
    <td align="center" width="25%">
      <h3><code>378 MB</code></h3>
      <sub><strong>Distilled Edge SLM</strong><br />Qwen3-0.6B v3 (Q4_K_M GGUF)</sub>
    </td>
    <td align="center" width="25%">
      <h3><code>2.80 s</code></h3>
      <sub><strong>Laptop CPU p50 Latency</strong><br />&lt;1.0 s GPU · 0 ms WASM fallback</sub>
    </td>
    <td align="center" width="25%">
      <h3><code>28</code> Genres</h3>
      <sub><strong>Infinite Procedural Audio</strong><br />SoundFont2 + ZDF VA + Modal Scales</sub>
    </td>
    <td align="center" width="25%">
      <h3><code>0</code> <code>unsafe</code></h3>
      <sub><strong>Pure Safe Rust Core</strong><br /><code>#![forbid(unsafe_code)]</code> · Zero Cloud</sub>
    </td>
  </tr>
</table>

</div>

---

## Outline

- [Visual Showcase — One Rust Core, Three Live Surfaces](#visual-showcase--one-rust-core-three-live-surfaces)
  - [1. 3D Web Hardware Studio & Narrated Film (`apps/web`)](#1-3d-web-hardware-studio--narrated-film-appsweb)
  - [2. Reference Desktop Hardware GUI & Autonomous MCP Radio (`crates/audio-engine` + `crates/radio-director`)](#2-reference-desktop-hardware-gui--autonomous-mcp-radio-cratesaudio-engine--cratesradio-director)
  - [3. Android Pocket Hardware (`apps/android`)](#3-android-pocket-hardware-appsandroid)
- [Industrial Design — Blender 5.2 Cycles Renders](#industrial-design--blender-52-cycles-renders)
- [The Why — Motivation](#the-why--motivation)
  - [WALL-E Meets Teenage Engineering](#wall-e-meets-teenage-engineering)
  - [Why Tiny DJ SLMs + Procedural Rust Beat Raw AI Audio](#why-tiny-dj-slms--procedural-rust-beat-raw-ai-audio)
  - [The 28-Genre Sonic Universe & 5-Mode Shared OLED (`@nullfunk/screen`)](#the-28-genre-sonic-universe--5-mode-shared-oled-nullfunkscreen)
- [Quickstart — Play in 60 Seconds](#quickstart--play-in-60-seconds)
  - [1. Download the Pre-Trained Offline Models (Optional — 0 ms Rust Fallback Built In)](#1-download-the-pre-trained-offline-models-optional--0-ms-rust-fallback-built-in)
  - [2. Run the 3D Web Presentation & Live Synth (`apps/web`)](#2-run-the-3d-web-presentation--live-synth-appsweb)
  - [3. Run the Reference Desktop Native GUI (`./start-nullfunk.sh`)](#3-run-the-reference-desktop-native-gui-start-nullfunksh)
  - [4. Build & Install the Android Pocket App (`apps/android`)](#4-build--install-the-android-pocket-app-appsandroid)
  - [5. Run the Rust Test Suite, WASM Build & Autonomous MCP CLI](#5-run-the-rust-test-suite-wasm-build--autonomous-mcp-cli)
- [Architecture & DSP Pipeline](#architecture--dsp-pipeline)
  - [1. Unified Multi-Target Workspace (`crates/` + `packages/` + `apps/`)](#1-unified-multi-target-workspace-crates--packages--apps)
  - [2. Pure Safe Rust Procedural Audio & Mastering DSP Chain](#2-pure-safe-rust-procedural-audio--mastering-dsp-chain)
  - [3. 4-Tier Pluggable Inference & Compact v3 Wire Schema](#3-4-tier-pluggable-inference--compact-v3-wire-schema)
  - [4. Security by Design (Aikido)](#4-security-by-design-aikido)
- [Offline SLM Benchmarks](#offline-slm-benchmarks)
  - [Real 100% Offline Sample Outputs (`LFM2.5-1.2B Q4_K_M`)](#real-100-offline-sample-outputs-lfm25-12b-q4_k_m)
- [Partner Technologies & Stack](#partner-technologies--stack)
- [Repository Map](#repository-map)
  - [Further Reading](#further-reading)

---

## Visual Showcase — One Rust Core, Three Live Surfaces

A **single pure-Rust workspace** (`crates/`) and a **shared OLED screen & 4-tier AI inference layer** (`packages/`) compile into **three complete, runnable applications** plus **publicly hosted offline DJ models**.

### 1. 3D Web Hardware Studio & Narrated Film (`apps/web`)
> **"The presentation is the app."** Opens with a narrated product film featuring holographic Victor & Imanol presenters (voiced with local offline Chatterbox TTS), then hands straight into **Explore 3D** — a real-time studio simulation wired two-way to the live **708 KB Rust WebAssembly `AudioWorklet`** (`packages/wasm-pkg`). **[▶ Watch the full 2-minute web demo on Loom](https://www.loom.com/share/e87fbd0a271948d79fec520a4c91cf58)**.

- **Tactile 3D Hardware:** Drag the knurled chrome **TUNE** and matte-black **VOLUME** knobs with physical detent clicks, or tap backlit keys **1–6** (`berlin-techno`, `acid-house`, `dub-techno`, `synthwave`, `jazz`, `ambient`).
- **Glass Synth Overlay (`TAB`):** Full 28-genre bank with family filters, 7 real-time Radio DSP faders, 5 audio-reactive OLED modes, 6 hardware color palettes, live model telemetry, and the Survivor Field Log prompt box.
- **Zero-Setup Offline Audio:** Streams `TimGM6mb.sf2` SoundFont2 asynchronously into WASM and routes prompts through `@nullfunk/inference` (`local-llama` → WebGPU ONNX / WASM GGUF → instant 0 ms WASM director).

<table>
  <tr>
    <td align="center" width="50%">
      <img src="assets/screenshots/web-film-live-demo.png" alt="NF-01 3D Live Demo — Berlin Techno WASM Rust Synth" width="100%" /><br />
      <sub><strong>Live 3D Hardware Demo — <code>BERLIN TECHNO</code> (WASM Rust Synth)</strong><br />Real-time audio-reactive wireframe mesh, waveform landscape &amp; 28-genre procedural audio.</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/screenshots/web-film-json-directive.png" alt="NF-01 3D Blueprint — Live DjDirective JSON Projection" width="100%" /><br />
      <sub><strong>Natural-Language Prompt → <code>DjDirective</code> JSON</strong><br /><code>"orange dust drifting across the dry basin"</code> steered into microtonal <code>D maqam bayati</code>.</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="assets/screenshots/web-film-offline.png" alt="NF-01 3D Low-Angle Profile — 100% Airplane Mode" width="100%" /><br />
      <sub><strong>100% Airplane Mode — <code>OP-1 RIG</code> OLED &amp; Weathered Chassis</strong><br />Knurled chrome encoder, rust patina chamfer, spinning tape reels &amp; ballistic VU meter.</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/screenshots/web-film-partners.png" alt="NF-01 3D Studio — Holographic Presenters &amp; BIG BERLIN HACK Partners" width="100%" /><br />
      <sub><strong>Holographic Presenters &amp; Partner Blueprint Stage</strong><br />Google DeepMind · Distil Labs · Tavily · Aikido etched onto the interactive 3D studio floor.</sub>
    </td>
  </tr>
</table>

<p align="center">
  <img src="assets/screenshots/web-nf01-synth-overlay.png" alt="NULLFUNK NF-01 Glass Synth Overlay (TAB)" width="100%" /><br />
  <sub><strong>Interactive Glass Synth Overlay (<code>TAB</code>):</strong> Full 28-genre bank, 7 live DSP faders, 5 OLED modes, 6 palettes &amp; Survivor Field Log.</sub>
</p>

---

### 2. Reference Desktop Hardware GUI & Autonomous MCP Radio (`crates/audio-engine` + `crates/radio-director`)
> **Native Rust `eframe` console** with zero-latency `cpal` stereo output, MIDI/WAV export, OP-1 inspired color-coded rotary encoders, live animated Tape Engine & SVF filter curve, 3D harmonic mesh, **8 one-click curated demo presets** (`assets/demo-presets/`), and **Autonomous Wasteland Station Brain** over **MCP (stdio JSON-RPC 2.0)**.

<p align="center">
  <img src="assets/screenshots/desktop-gui.png" alt="NULLFUNK NF-01 Reference Desktop Native Hardware GUI" width="100%" />
</p>

- **One-Command Launcher (`./start-nullfunk.sh`):** Auto-detects Vulkan GPU or CPU `llama-server`, launches the native GUI, and cleanly shuts down the local SLM on exit.
- **Living Wasteland Simulation (`nullfunk-director`):** Tracks time-of-day (`Dawn / AshDay / Dusk / Midnight`), weather (`Clear / AshRain / DustWind / IonosphereStorm`), geomagnetic `Solar Kp`, and solar battery trickle-charge across 5-phase broadcast arcs.

---

### 3. Android Pocket Hardware (`apps/android`)
> **"The Real Thing"** — a native `arm64-v8a` Android 10+ pocket radio-synth (tested on Pixel 9 Pro / Tensor G4, **16 KB ELF page-size aligned** for Android 15/16) with native Rust JNI audio (`libnullfunk_android.so`), optional on-device `llama.cpp` (`libllama_android.so`, `armv8.2-a+dotprod+fp16`), and the **interactive NF-01 Visual Stage + `@nullfunk/screen` OLED faceplate** rendered 100% offline.

<table>
  <tr>
    <td align="center" width="50%">
      <img src="assets/screenshots/android-faceplate-wireframe.png" alt="NF-01 Android Pocket App — NF-01 Chassis Stage & Wireframe OLED" width="340" /><br />
      <sub><strong><code>NF-01 CHASSIS</code> Stage + <code>WIREFRAME</code> OLED</strong><br />On-device <code>Qwen3-0.6B v3 Q4_K_M</code> ready (2.8 s) · 28-channel tuner &amp; live DSP rack.</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/screenshots/android-faceplate-thinking.png" alt="NF-01 Android Pocket App — Holo Terrain Stage & Live AI Thinking Telemetry" width="340" /><br />
      <sub><strong><code>HOLO TERRAIN</code> Stage + <code>OP-1 RIG</code> + Live <code>AI THINKING</code></strong><br />Real-time <code>NullfunkAndroid.getModelState()</code> telemetry steering <code>"salty green"</code> offline.</sub>
    </td>
  </tr>
</table>

---

## Industrial Design — Blender 5.2 Cycles Renders

Built from scratch in **Blender 5.2 LTS** (`labs/3d-model/nf01/nf01_scene.blend`): brushed gunmetal anodized wedge chassis, subtle salt-rust patina along the lower chamfer, engraved `NULLFUNK` side badge & 3.5 mm minijack, six translucent backlit preset keys, knurled chrome `TUNE / SELECT` & ribbed `VOLUME` encoders, and a recessed 3:2 glass display over an architectural blueprint floor.

<table>
  <tr>
    <td align="center" width="50%">
      <img src="apps/web/public/reference/nf01_hero.png" alt="NF-01 Blender Cycles — Hero View" width="100%" /><br />
      <sub><strong>Cycles Hero View</strong> — Brushed gunmetal wedge on architectural blueprint mat</sub>
    </td>
    <td align="center" width="50%">
      <img src="apps/web/public/reference/nf01_detail.png" alt="NF-01 Blender Cycles — Macro Tactile Detail" width="100%" /><br />
      <sub><strong>Cycles Macro Detail</strong> — Knurled chrome SELECT encoder, dust wear &amp; recessed glass</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="apps/web/public/reference/nf01_side.png" alt="NF-01 Blender Cycles — Side Profile & NULLFUNK Engraving" width="100%" /><br />
      <sub><strong>Cycles Side Profile</strong> — Wedge geometry, 3.5 mm jack, NULLFUNK engraving &amp; rust patina</sub>
    </td>
    <td align="center" width="50%">
      <img src="apps/web/public/reference/nf01_topdown.png" alt="NF-01 Blender Cycles — Top-Down Control Surface" width="100%" /><br />
      <sub><strong>Cycles Top-Down</strong> — Clean ergonomic control surface &amp; 1–6 tactile preset keys</sub>
    </td>
  </tr>
</table>

<details>
<summary><strong>Explore More: Low-Angle Cycles Shot, Wasteland Concept Art &amp; Hardware SVG Schematics</strong></summary>

<br />

<p align="center">
  <img src="apps/web/public/reference/nf01_lowangle.png" alt="NF-01 Blender Cycles — Low-Angle Dramatic Shot" width="800" />
</p>

<table>
  <tr>
    <td align="center" width="50%">
      <img src="assets/concept-render-hero.png" alt="NULLFUNK NF-01 Concept Hero Render" width="100%" /><br />
      <sub>Concept Hardware Hero Render</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/concept-render-world.png" alt="NULLFUNK NF-01 Wasteland Environment Render" width="100%" /><br />
      <sub>Wasteland Environment Concept</sub>
    </td>
  </tr>
</table>

<p align="center">
  <img src="assets/concept-hardware-schematic.svg" alt="NULLFUNK NF-01 Hardware Schematic" width="760" />
</p>

<p align="center">
  <img src="assets/ui-radio-faceplate.svg" alt="NULLFUNK NF-01 Radio Faceplate UI" width="760" />
</p>

<p align="center">
  <img src="assets/ui-dj-console.svg" alt="NULLFUNK NF-01 Autonomous DJ Console UI" width="760" />
</p>

</details>

---

## The Why — Motivation

### *WALL-E Meets Teenage Engineering*
> You are the last survivor in a quiet, post-apocalyptic world. The cloud is gone, the satellites are dark, and every broadcast tower on the horizon has fallen silent. All you have is **NULLFUNK NF-01** — a weathered, battery-powered hardware radio-synth built with the tactile precision of Teenage Engineering and the dust-worn warmth of WALL-E.

Turn the dial or whisper a two-word mood into the field log — *"salty green"*, *"spicy berlin"*, *"3 AM ash snow, I can't sleep"*, *"copper wire sparking in the bunker"* — and the radio invents a living station on the spot, generating endless, never-repeating music across **28 distinct genres *ad eternum*** with zero internet connection.

### Why Tiny DJ SLMs + Procedural Rust Beat Raw AI Audio
Most AI music systems either require massive cloud GPUs (streaming audio diffusion that fails the moment Wi-Fi drops) or ask an LLM to emit hundreds of raw note-by-note MIDI events (slow, fragile, repetitive 4-bar loops that hallucinate off-key notes).

**NULLFUNK NF-01 flips the architecture:** separate **musical taste & world-building** (handled by a distilled sub-1B Small Language Model) from **real-time synthesis & composition** (handled by a deterministic, studio-grade pure-Rust procedural audio engine).

| Dimension | Raw LLM MIDI / Cloud Audio | **NULLFUNK NF-01 (`DjDirective` + Procedural Rust)** |
|---|---|---|
| **Connectivity** | Cloud GPU required or fragile local loops | **100% airplane-mode offline** on Desktop, Browser, and Android |
| **Output Budget** | 800–1,500 tokens per 4-bar clip (or raw audio) | **~73–118 tokens** compact JSON directive (`v3`) |
| **Offline Latency** | 4–12 s dead air on CPU | **2.80 s p50 on laptop CPU** (`<1.0 s` GPU; **0 ms** WASM fallback) |
| **Model Footprint** | 2B–7B+ parameters | **378 MB** (`Qwen3-0.6B v3 Q4_K_M`) – **697 MB** (`LFM2.5-1.2B Q4_K_M`) |
| **Playback Length** | Fixed 4-bar loop or 30 s clip | **Infinite, never-repeating** polymetric & harmonic evolution |
| **Musicality & Safety** | Can hallucinate off-key notes or blow up audio | **Guaranteed scale-lock, pocket groove & clamped DSP bounds** (`#![forbid(unsafe_code)]`) |
| **Human Interface** | Technical DAW prompts | **Synesthetic vibes, survivor scenes & tactical live stem edits** |

### The 28-Genre Sonic Universe & 5-Mode Shared OLED (`@nullfunk/screen`)
Every genre has bespoke rhythm pockets, 8th/16th swing, harmonic progressions, scale/microtonal tuning (including Western modes, Japanese `D hirajoshi`, `C in-sen`, microtonal `D maqam bayati`, and Just Intonation), and instrument racks:

| Family | Genres (`DjDirective.genre`) | Signature Instruments & Feel |
|---|---|---|
| **Atmospheric & Chamber (5)** | `ambient`, `dark-ambient`, `drone`, `classical`, `neo-classical` | SF2 Grand Piano, Cello, Strings, Harp, Pipe Organ, wine-glasses, beating Reese drone |
| **Warm & Organic Grooves (7)** | `lofi-hiphop`, `jazz`, `bossa-nova`, `soul-funk`, `reggae-dub`, `downtempo`, `afrobeat` | SF2 Upright Bass, Rhodes EP, Vibraphone, Nylon Guitar, Clavinet, Brass, Organ skank, RE-201 Dub |
| **Club & Electronic (7)** | `berlin-techno`, `minimal-techno`, `dub-techno`, `acid-house`, `house`, `deep-house`, `melodic-techno` | 24 dB/oct ZDF Ladder 303 Acid, 909/808 kits, JP-8000 SuperSaw, Juno BBD Chorus |
| **Retro, Dream & Rock (5)** | `synthwave`, `vaporwave`, `shoegaze`, `post-rock`, `rock` | Juno PWM Pads, DX7 FM Bell, SF2 Overdriven & Steel Guitars, lush wall-of-sound reverb |
| **Bass & Breakbeat (4)** | `trap`, `dubstep`, `drum-and-bass`, `liquid-dnb` | 808 Sub/Snare, notched wobble, 172 BPM rolling breakbeats, lush Rhodes 9ths |

Across both Web 3D and Android, **`@nullfunk/screen`** renders an audio-reactive OLED display with **5 real visual modes** (`Wireframe` 3D terrain mesh, `OP-1 Rig` tape reels & ballistic VU, `Spectrum` 48-band DFT analyzer, `Topo Scan` Marching-Squares radar, and `Phosphor` XY Lissajous oscilloscope) and **6 hardware palettes** (`Amber`, `Phosphor Green`, `Ice Telemetry`, `VFD Cyan`, `Alert Red`, `Paper Mono`).

---

## Quickstart — Play in 60 Seconds

> **No install needed:** the 3D web studio (film, holograms, live Rust synth) runs at **[nullfunk.pixeletes.com](https://nullfunk.pixeletes.com)**. The in-browser AI model isn't hosted there; run locally with the models below for that.

### 1. Download the Pre-Trained Offline Models *(Optional — 0 ms Rust Fallback Built In)*
Pre-trained **NULLFUNK NF-01 v3 (`Qwen3-0.6B` Compact)** weights are hosted on Hugging Face at **[`imanolgo/nullfunk-dj-v3-qwen3-0.6b`](https://huggingface.co/imanolgo/nullfunk-dj-v3-qwen3-0.6b)**. Download both **WebGPU ONNX (`q4f16`, 538 MB)** and **GGUF (`Q4_K_M`, 378 MB)** with plain `curl`:

```bash
./distil/download_models.sh          # downloads BOTH WebGPU ONNX + GGUF Q4_K_M
./distil/download_models.sh onnx     # WebGPU ONNX only (for apps/web)
./distil/download_models.sh gguf     # GGUF Q4_K_M only (for Android / wllama / llama-server)
```

### 2. Run the 3D Web Presentation & Live Synth (`apps/web`)
```bash
# Optional: start local offline llama-server for ~1.0–2.8s AI DJ steering
# (Skip this step to run 100% offline via the built-in Rust WASM director!)
llama-server -m distil/nullfunk-dj-v3-qwen3-0.6b-q4.gguf --jinja --reasoning off \
  --host 127.0.0.1 --port 8080 -t 4 -c 2048

# Launch the 3D Web app (proxies /api/llm -> http://127.0.0.1:8080)
cd apps/web
npm install
npm run dev
```
> **Controls:** Watch the narrated product film or click **Explore 3D** to enter the studio. Drag the **TUNE / VOLUME** knobs, press keys **1–6** for instant station presets, or press **`TAB`** to open the full 28-genre glass synth overlay & AI DJ prompt bar (`Esc` closes).

### 3. Run the Reference Desktop Native GUI (`./start-nullfunk.sh`)
Starts local `llama-server` (Vulkan GPU if available, else CPU), builds/opens the native `eframe` Hardware GUI, and cleanly stops `llama-server` on exit:

```bash
./start-nullfunk.sh          # starts at 91.3 MHz (Lo-Fi Shelter)
./start-nullfunk.sh 94.2     # or jump straight to Berlin Techno (94.2) / Jazz (92.8)
```

**Prompts to try in the Survivor Field Log:**
- **Synesthetic vibes:** `salty green` · `spicy berlin` · `fresh and nice` · `velvet rust` · `burnt honey`
- **Survivor scenes:** `It's 3 AM, ash rain on the roof, I can't sleep` · `Solar flare just lit up the sky, sprinting back to the hatch!` · `copper wire sparking in the bunker`
- **Tactical live edits:** `Stay on this station, drop the drums and leave just the haze` · `Keep this frequency, darken the tone and add heavy cassette wear`
- **Modal & world scales:** `Give me dark E phrygian 303 acid from the reactor basement` · `Smoky late-night D dorian jazz` · `orange dust drifting across the dry basin`

### 4. Build & Install the Android Pocket App (`apps/android`)
Full NDK, 16 KB alignment, and on-device GGUF push steps are in [`apps/android/README.md`](apps/android/README.md):

```bash
cd apps/android
gradle assembleDebug   # optionally set LLAMA_CPP_DIR=/path/to/llama.cpp for on-device GGUF
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

### 5. Run the Rust Test Suite, WASM Build & Autonomous MCP CLI
```bash
# Run all workspace unit & schema tests (audio-engine, radio-director, wasm, android)
cargo test --workspace

# Rebuild the 708 KB release WebAssembly core
cargo build --release --target wasm32-unknown-unknown -p nullfunk-wasm
wasm-bindgen --target web --out-dir packages/wasm-pkg \
  target/wasm32-unknown-unknown/release/nullfunk_wasm.wasm

# Run the autonomous wasteland station brain over MCP stdio
cargo run -p nullfunk-radio-director -- status
cargo run -p nullfunk-radio-director -- direct \
  --prompt "salty green" \
  --engine-bin target/release/nullfunk-audio-engine
```

---

## Architecture & DSP Pipeline

### 1. Unified Multi-Target Workspace (`crates/` + `packages/` + `apps/`)
Instead of re-implementing synthesis or station logic per platform, a single safe Rust workspace compiles to **WebAssembly**, **Android arm64 JNI**, and **Desktop native binaries**, while two shared TypeScript packages power the OLED display and 4-tier AI inference everywhere:

```mermaid
flowchart TB
    subgraph RUST["Unified Safe Rust Workspace (crates/ · #![forbid(unsafe_code)])"]
        AE["crates/audio-engine<br/>28 Genres · SoundFont2 (from_bytes) · ZDF Ladder<br/>Dattorro Plate · RE-201 Tape · SSL Comp · Limiter"]
        RD["crates/radio-director<br/>WorldState · ShowScheduler · GenreMemory<br/>PromptBuilder · Deterministic Offline Fallback"]
        WASM["crates/nullfunk-wasm<br/>708 KB release .wasm (wasm-bindgen)"]
        ANDR["crates/nullfunk-android<br/>1.5 MB arm64-v8a JNI .so (16 KB aligned)"]
        AE --> WASM
        RD --> WASM
        AE --> ANDR
        RD --> ANDR
    end

    subgraph SHARED["Shared TypeScript Packages (packages/)"]
        SCR["@nullfunk/screen<br/>OLED Renderer · 5 Audio-Reactive Modes<br/>Visual Stage · Live ModelActivity Beacon · 6 Palettes"]
        INF["@nullfunk/inference<br/>4-Tier Pluggable Orchestrator<br/>android-native → local-llama → browser → wasm-fallback"]
    end

    subgraph WEB["apps/web — 3D Hardware Simulation & Film"]
        AW["Web Audio AudioWorklet<br/>(Stereo Ring Buffer + Async TimGM6mb.sf2)"]
        R3F["Three.js / R3F Studio Scene<br/>Live CanvasTexture + 2-Way Knobs/Keys + TAB Synth"]
        WASM --> AW --> R3F
        SCR --> R3F
        INF --> AW
    end

    subgraph ANDROID["apps/android — Pocket Hardware"]
        AT["Android AudioTrack (44.1 kHz Stereo Float)"]
        LLAMA["libllama_android.so (On-Device llama.cpp GGUF)"]
        WV["Offline WebViewAssetLoader<br/>Visual Stage + Shared @nullfunk/screen + Telemetry"]
        ANDR --> AT
        ANDR --> WV
        LLAMA --> WV
        SCR --> WV
    end
```

### 2. Pure Safe Rust Procedural Audio & Mastering DSP Chain
Zero `unsafe` code, zero external audio plugins — every note, filter, and mastering stage runs in real time inside `crates/audio-engine`:

```mermaid
flowchart LR
    SEQ["28-Genre Shared-Harmony Sequencer<br/>(Genre Pocket · 8th/16th Swing · Markov & Polymetric 3/4/5/7 Drift)"] --> VOICES["SoundFont2 (TimGM6mb.sf2) + ZDF VA Synths + Catmull-Rom WAVs<br/>(24dB Ladder · PolyBLEP PWM · 7-Osc SuperSaw · 2-Pair FM Rhodes)"]
    VOICES --> TRACK["Per-Track Chain<br/>(5ms Mute Ramp · Nonlinear SVF · Juno-106 BBD Chorus · Sidechain)"]
    TRACK --> SENDS["180 Hz HPF Sends<br/>(RE-201 Space Echo + 6-Tap ER True-Stereo Dattorro Plate)"]
    TRACK --> BUS["Master Radio Bus<br/>(Macro SVF · Phase-Coherent Tape Wear · RF Static Crackle)"]
    SENDS --> BUS
    BUS --> GLUE["Mastering Polish<br/>(120 Hz Mono Sub · Pultec Tone EQ · SSL Soft-Knee Comp · 2.9ms Lookahead Limiter)"]
```

### 3. 4-Tier Pluggable Inference & Compact v3 Wire Schema
Across Web and Android, **`@nullfunk/inference`** automatically selects the fastest available offline backend and streams live `ModelActivity` state (`loading` → `thinking` → `generating` → `applying` → `ready` / `fallback`) to the OLED screen and HUD:
1. **Tier 1 (`android-native`):** On-device `llama.cpp` (`libllama_android.so`) running `Qwen3-0.6B v3` or `Qwen3.5-0.8B` GGUF natively on ARM64.
2. **Tier 2 (`local-llama`):** Local `llama-server` (`127.0.0.1:8080`, proxied via `/api/llm` in Vite) on Vulkan/CUDA/Metal GPU or CPU.
3. **Tier 3 (`browser-onnx` / `browser-gguf`):** In-browser local inference via `@huggingface/transformers` (WebGPU `q4f16` ONNX) or `@wllama/wllama` (WASM GGUF).
4. **Tier 4 (`wasm-fallback`):** Instant 0 ms `crates/radio-director` heuristic engine compiled right into `nullfunk-wasm` and `nullfunk-android`.

For **v3 (`Qwen3-0.6B` Compact)**, we generated a **3,500-row Gemini teacher dataset** (`distil/build_dataset_v3.py`, stratified across all 28 genres, 2× oversampled on modal scales & tactical stem mutes) and introduced a backwards-compatible minified JSON wire schema (`s,l,g,b,k,e,m,fm,fc,fr,rs,tw,dm,rm,tb,mr` with `lp|hp|bp|nt` filter aliases):

```json
{"s":"NF-01 // ASH-RAIN","l":"Ash falls on the roof. Sleep tight and let the signal carry you.","g":"ambient","b":64,"k":"D dorian","e":0.24,"m":0.32,"fm":"lp","fc":1400,"fr":0.18,"rs":0.35,"tw":0.48,"dm":0.45,"rm":0.76,"tb":6,"mr":["drums"]}
```

Result: **~26–29% fewer output tokens**, **2.2× faster CPU latency (`2.80 s` p50)**, and **+38% higher explicit constraint accuracy (`7/8`, `3/3` modal scales)** at just **378 MB**. Export pipeline: [`distil/export_onnx_q4f16.sh`](distil/export_onnx_q4f16.sh).

### 4. Security by Design (Aikido)
- **`#![forbid(unsafe_code)]`** across the Rust audio engine and director crates.
- **Defense-in-Depth LLM Validation:** Every numeric field (`bpm`, `energy`, `filter_cutoff`, `filter_resonance <= 0.85`, `transition_bars`, etc.) and enum is strictly validated and clamped in `schema.rs` before reaching any DSP filter or sequencer — untrusted model output can never trigger panics, NaN/Inf blowups, filter self-oscillation spikes, or DoS loops.
- **Zero Hardcoded Secrets & Hardened CI:** All optional online keys load from environment variables (`.env` gitignored), offline mode only binds `127.0.0.1`, and Aikido SAST/CVE/XSS/SSRF/path-traversal findings are remediated and guarded by `.githooks/pre-commit` ([`SECURITY.md`](SECURITY.md)).
- **Final Aikido scan:** repository `nullfunk` on `main`, 0 critical · 1 high · 2 medium · 1 low remaining after 54 issues solved ([screenshot](assets/screenshots/aikido-final-scan.png), details in [`SECURITY.md`](SECURITY.md#final-aikido-scan-scan-3-submission)).

---

## Offline SLM Benchmarks

Evaluated **100% offline** across a **24-prompt suite** (6 synesthetic vibes, 6 survivor scenes, 4 tactical single-channel edits, 4 explicit genre + modal scale prompts, 4 `AUTO-DJ SHIFT` transitions) on **Intel Core i7-10710U (4 threads) + NVIDIA GTX 1650 Max-Q (Vulkan)**. Full methodology & raw JSON: [`distil/BENCHMARKS_V2.md`](distil/BENCHMARKS_V2.md) · [`distil/HF_MODEL_CARD_V3.md`](distil/HF_MODEL_CARD_V3.md).

| Model & Format | Size | GPU p50 | CPU p50 | Strict JSON | Zero Jargon | Authentic BPM | Constraints (8) | Best Target |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| **`Qwen3-0.6B v3` (`Q4_K_M` GGUF)** | **378 MB** | `<1.0 s` | **2.80 s** (`46.1 tok/s`) | **24/24 (100%)** | **24/24 (100%)** | **24/24 (100%)** | **7/8 (88%)** | **Android ARM64 · CPU · Browser `wllama`** |
| **`Qwen3-0.6B v3` (`q4f16` ONNX)** | 538 MB | `~1.3–1.8 s`* | 11.7 s (CPU)* | 21/24 (88%) | **24/24 (100%)** | 21/24 (88%) | 5/8 (63%) | **In-Browser WebGPU (`@huggingface/transformers`)** |
| **`LFM2.5-1.2B v2` (`Q4_K_M` GGUF)** | 697 MB | **2.05 s** (`99.9 tok/s`) | 12.75 s | **24/24 (100%)** | **24/24 (100%)** | **24/24 (100%)** | **8/8 (100%)** | **Desktop Vulkan/CUDA/Metal GPU** |
| `Qwen3.5-0.8B v2` (`Q4_K_M` GGUF) | 510 MB | **1.69 s** (`97.8 tok/s`) | 5.92 s | **24/24 (100%)** | **24/24 (100%)** | 22/24 (92%) | 6/8 (75%) | Alternative Mobile / CPU Baseline |
| *Baseline: `Qwen3-0.6B v2` (`Q4_K_M`)* | 378 MB | 1.38 s | 6.23 s | 24/24 (100%) | 23/24 (96%) | 22/24 (92%) | 4/8 (50%) | Pre-v3 Dense Transformer Baseline |

*\*`q4f16` ONNX targets WebGPU FP16 shaders in Chromium/Chrome; on CPU-only devices use `v3 GGUF Q4_K_M`.*

### Real 100% Offline Sample Outputs (`LFM2.5-1.2B Q4_K_M`)

| Listener Input | Genre · BPM · Key · Callsign | In-World `dj_log` |
|---|---|---|
| `"salty green"` | `downtempo` · `84 BPM` · `D dorian` · `BRINE & MOSS RELAY` | *"Ash rain tapping on the salt-crusted dish tonight. Moss is creeping up the seawall, turning the concrete green. Stay dry out there, friend."* |
| `"spicy berlin"` | `berlin-techno` · `136 BPM` · `E phrygian` · `SPREE BUNKER 09` | *"Clear sky over the concrete ruins tonight. Found a hot brick stove in the bunker—letting the heat and a little chili spice wake the concrete up."* |
| `"It's 3 AM, ash rain on the roof, I can't sleep"` | `ambient` · `68 BPM` · `F minor` · `NF-01 // ASH ROOFTOP` | *"Ash rain's tapping on the tin roof while the clock ticks past 3. Letting the night air drift over the vents—rest easy, I'll keep the dial warm."* |
| `"Solar flare just lit up the sky, sprinting back to the hatch!"` | `drum-and-bass` · `172 BPM` · `E minor` · `CORONA RELAY 09` | *"Sky just turned blinding white over the ridge. Keep your head down and sprint for the iron hatch—I'll hold the beacon open till you clear the blast door."* |
| `"Stay on this station, drop the drums and leave just the haze"` | `dub-techno` · `114 BPM` · `F minor` *(muted: `drums`)* | *"Ash rain tapping on the skylight. Pulling the pulse back so the haze can hang over the bunker a little longer. Stay dry out there."* |
| `"Give me dark E phrygian 303 acid from the reactor basement"` | `acid-house` · `128 BPM` · `E phrygian` · `REACTOR-303 // SUBLEVEL HAZE` | *"Clear sky above the hatch, but the cellar pipes are singing low and wet. Pulling cold current from the reactor core for you. Stay warm down there."* |

---

## Partner Technologies & Stack

| Partner | Role in NULLFUNK NF-01 | Track / Side Challenge |
|---|---|---|
| **Distil Labs** | Synthetic data generation, LLM-as-a-judge evaluation, and LoRA distillation of `Qwen3-0.6B`, `Qwen3.5-0.8B`, and `LFM2.5-1.2B` into offline GGUF & WebGPU ONNX radio directors. | **Main Track:** *Going Offline* |
| **Google DeepMind (Gemini & Antigravity)** | Core engineering workflow + 3,500-row Gemini teacher dataset generation (`distil/build_dataset_v3.py`) and hybrid benchmarking. | **Side Challenge:** *Best use of Gemini* |
| **Tavily** | Real-time music theory, modal scale, and genre production research grounding the 28-genre engine and style briefs. | **Side Challenge:** *Best use of Tavily* |
| **Aikido** | Automated SAST, Cargo/npm/Python dependency CVE checks, secret detection, and remediation tracking (`SECURITY.md`). | **Side Challenge:** *Most Secure Build* |

- **Audio & Core Engine:** Rust (Edition 2024, `#![forbid(unsafe_code)]`), `rustysynth` (SoundFont2), `cpal`, `hound`, `midir`, `eframe`, `wasm-bindgen`, Android NDK JNI.
- **Offline AI & Distillation:** Distil Labs, `llama.cpp` / `llama-server` (Vulkan / CPU / ARM64), `@huggingface/transformers` (WebGPU ONNX `q4f16`), `@wllama/wllama` (WASM GGUF), Hugging Face Hub.
- **3D Web & Visuals:** React 19, TypeScript, Vite 8, Three.js / React Three Fiber (`@react-three/fiber`, `drei`, `postprocessing`), Blender 5.2 LTS (Cycles + Blender MCP), HTML5 2D Canvas (`@nullfunk/screen`), Chatterbox TTS (offline presenter voice cloning).
- **Mobile:** Kotlin, Android SDK 35 / NDK 27, CMake (`16 KB` page-aligned `.so`), `AudioTrack`, `WebViewAssetLoader`.

---

## Repository Map

```text
nullfunk/
├── Cargo.toml                  # Unified Rust workspace (audio-engine, radio-director, wasm, android)
├── start-nullfunk.sh           # One-command Desktop launcher (llama-server + native GUI)
├── ARCHITECTURE.md             # Deep-dive system architecture, MCP & DSP diagrams
├── SECURITY.md                 # Aikido security audit log & defense-in-depth controls
├── crates/
│   ├── audio-engine/           # Pure safe Rust 28-genre procedural audio engine & DSP
│   ├── radio-director/         # Wasteland WorldState, ShowScheduler, MCP client & offline fallback
│   ├── nullfunk-wasm/          # Unified wasm-bindgen core (audio-engine + radio-director)
│   └── nullfunk-android/       # Unified Android arm64 JNI bridge (16 KB page-size aligned)
├── packages/
│   ├── wasm-pkg/               # Compiled 708 KB release nullfunk_wasm_bg.wasm + TS bindings
│   ├── screen/                 # Shared OLED renderer (5 modes, Visual Stage, 6 palettes, Android faceplate)
│   └── inference/              # 4-tier pluggable AI DJ orchestrator + ModelActivity telemetry
├── apps/
│   ├── web/                    # 3D Three.js product film + Explore 3D + TAB synth overlay (README)
│   └── android/                # Offline Android pocket app + on-device llama.cpp (README)
├── distil/                     # Distil Labs v2/v3 datasets, configs, ONNX/GGUF export & benchmarks
├── assets/                     # Logos, concept renders, SVG schematics, demo presets & app screenshots
├── labs/                       # R&D studios (Blender 3D model, Chatterbox voice lab, OP-1 visuals)
└── tools/                      # Offline benchmark harnesses & local creative tooling
```

### Further Reading
- [`ARCHITECTURE.md`](ARCHITECTURE.md) — Multi-target architecture, signal pipeline, and canonical `DjDirective` contract
- [`apps/web/README.md`](apps/web/README.md) — 3D Web presentation, controls, and studio scene layout
- [`apps/android/README.md`](apps/android/README.md) — Cross-compiling Rust JNI, syncing `@nullfunk/screen`, and pushing GGUF to Pixel
- [`distil/BENCHMARKS_V2.md`](distil/BENCHMARKS_V2.md) & [`distil/HF_MODEL_CARD_V3.md`](distil/HF_MODEL_CARD_V3.md) — Full offline SLM benchmark suite & Hugging Face model card
- [`assets/demo-presets/README.md`](assets/demo-presets/README.md) — 8 curated synesthetic & microtonal demo presets
- [`SECURITY.md`](SECURITY.md) — Aikido security checklist & audit trail

---

<div align="center">

Built with Rust, Distil Labs, Google Antigravity + Gemini, Tavily, and Aikido at **BIG BERLIN HACK 2026**.<br />
**Team `techno-oligarchs`** — [Victor Diaz](https://github.com/victordiaz) &amp; [Imanol Gomez](https://github.com/ImanolGo)

</div>
