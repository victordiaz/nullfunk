<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/nullfunk-logo.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/nullfunk-logo-light.svg" />
    <img src="assets/nullfunk-logo.svg" alt="nullfunk NF-01" width="380" />
  </picture>
</p>

# NULLFUNK NF-01 — Autonomous Post-Apocalyptic Offline Radio-Synth

> *"The airwaves are dead. The radio plays on."*  
> **BIG BERLIN HACK** (Nov 28–29, 2026 · Berlin, Germany)  
> **Project:** **NULLFUNK NF-01** · **Team:** `techno-oligarchs`  
> **Authors:** [Victor Diaz](https://github.com/victordiaz) & [Imanol Gomez](https://github.com/ImanolGo)  
> **Main Track:** Distil Labs — *Going Offline*  
> **Side Challenges:** Best use of Gemini (Google DeepMind) · Best use of Tavily · Most Secure Build (Aikido) · Visuals with F13

---

## The Concept

You are the last survivor alive in a post-apocalyptic world. There is no internet, no satellites, and no broadcast towers left standing. The only thing you have is **NULLFUNK NF-01** (*WALL-E meets Teenage Engineering*) — a weathered, battery-powered hardware radio-synth that **locally generates endless music across 28 richly distinct genres *ad eternum***.

Instead of a rigid FM frequency lookup table, NULLFUNK NF-01 maps **any mood, scene, or 2-word synesthetic vibe** (*"salty green"*, *"spicy berlin"*, *"fresh and nice"*, *"velvet rust"*, *"foggy pine"*) directly into genre, harmony, instrumentation, and post-apocalyptic Radio DSP:
- **28 Deeply-Crafted Genres** — from `ambient`, `dark-ambient`, `drone`, `classical`, `neo-classical`, `lofi-hiphop`, `jazz`, `bossa-nova`, `soul-funk`, `reggae-dub`, `downtempo`, `afrobeat` to `berlin-techno`, `minimal-techno`, `dub-techno`, `acid-house`, `house`, `deep-house`, `melodic-techno`, `synthwave`, `vaporwave`, `shoegaze`, `post-rock`, `rock`, `trap`, `dubstep`, `drum-and-bass`, and `liquid-dnb`.
- **Studio-Grade Pure Safe Rust Audio Engine (`labs/audio-engine`)** (`#![forbid(unsafe_code)]`) — multi-sampled **`rustysynth` SoundFont2 (`TimGM6mb.sf2`)** acoustic instruments + 38 CC0 WAVs (Catmull-Rom interpolation) + **24 dB/oct ZDF nonlinear Moog/TB-303 ladder filter**, **PolyBLEP PWM**, **7-oscillator JP-8000 SuperSaw**, **2-pair FM Rhodes**, **Juno-106 BBD stereo chorus**, **true-stereo Dattorro plate reverb with 6-tap Early Reflections**, **RE-201 tape dub delay**, **SSL-style soft-knee bus glue compressor**, **2.9 ms lookahead brickwall limiter**, shared Markov harmony, walking jazz bass, Bill Evans rootless voicings, and Brian-Eno polymetric evolution.
- **Autonomous Station Brain (`labs/radio-director`)** — a dedicated business-logic crate that simulates a living wasteland world (**Dawn / AshDay / Dusk / Midnight**, **Clear / AshRain / DustWind / IonosphereStorm**, geomagnetic **Solar Kp**, and solar battery trickle-charge), tracks broadcast show arcs and mood-ring continuity across all 28 genres, and steers the audio engine cleanly over **MCP (stdio JSON-RPC 2.0)**.
- **Post-Trained Offline DJ SLMs (Distil Labs `Qwen3-0.6B` / `Qwen3.5-0.8B` / `LFM2.5-1.2B`)** — distilled from `gemini-4-neon`, running 100% offline on laptop CPU, Vulkan GPU (`1.94 s` on GTX 1650), and **Android Pixel 9 Pro** (`labs/android-app`). Outputs a compact, frequency-free **16-field `DjDirective` JSON** + a haunting, understated in-world transmission log (zero DSP jargon).

---

## Live Applications: 3D Web Simulation & Android Faceplate

The core Rust audio engine (`crates/audio-engine`) and station brain (`crates/radio-director`) compile to **both** a **708 KB WebAssembly module** (`packages/wasm-pkg`) and a **16 KB-aligned Android arm64 JNI library** (`crates/nullfunk-android`), driving the **exact same `@nullfunk/screen` 2048×448 OLED display** across both targets with 5 real, audio-reactive visual modes (`Wireframe`, `OP-1 Rig`, `Spectrum`, `Topo Scan`, `Phosphor`) and live **AI Model Activity** telemetry (`loading` / `thinking` / `generating` / `ready` / `offline`).

### 3D Web Hardware Simulation (`apps/web`)
Interactive Three.js / React Three Fiber simulation with baked Cycles lighting, live WASM `AudioWorklet` stereo synthesis, async SoundFont2 streaming, two-way 3D knobs/keys, and the collapsible NF-01 Control Console:

<p align="center">
  <img src="assets/screenshots/web-3d-wireframe.png" alt="NULLFUNK NF-01 3D Web Simulation — Wireframe Mode & Control Console" width="780" />
</p>

| Detail View — `OP-1 Rig` + Amber OLED | Detail View — `Spectrum` + VFD Cyan OLED |
|---|---|
| <img src="assets/screenshots/web-3d-detail-op1.png" alt="NF-01 3D Detail OP-1 Rig" width="380" /> | <img src="assets/screenshots/web-3d-detail-spectrum.png" alt="NF-01 3D Detail Spectrum VFD Cyan" width="380" /> |

### Android Pocket Hardware ("The Real Thing", `apps/android`)
Runs the exact same `@nullfunk/screen` OLED display & faceplate inside an offline `WebViewAssetLoader`, backed by native Rust `AudioTrack` synthesis and on-device `llama.cpp` (`Qwen3.5-0.8B` GGUF):

| Default `Wireframe` OLED & 28-Genre Faceplate | Live `AI THINKING` Telemetry & `OP-1 Rig` |
|---|---|
| <img src="assets/screenshots/android-faceplate-wireframe.png" alt="NF-01 Android Faceplate — Wireframe Mode" width="320" /> | <img src="assets/screenshots/android-faceplate-thinking.png" alt="NF-01 Android Faceplate — AI Thinking & OP-1 Rig" width="320" /> |

---

## Hardware Renders & Industrial Design

<p align="center">
  <img src="assets/concept-render-hero.png" alt="NULLFUNK NF-01 Hero Hardware Render" width="760" />
</p>

<p align="center">
  <img src="assets/concept-render-world.png" alt="NULLFUNK NF-01 Wasteland Environment Render" width="760" />
</p>

### 3D Model Studio Renders (`labs/3d-model/`)

| Hero View | Tactile Detail |
|---|---|
| <img src="labs/3d-model/renders/shot_hero.png" alt="NF-01 3D Hero" width="380" /> | <img src="labs/3d-model/renders/shot_detail.png" alt="NF-01 3D Detail" width="380" /> |
| **Backlit Silhouette** | **Top-Down Control Surface** |
| <img src="labs/3d-model/renders/shot_backlit.png" alt="NF-01 3D Backlit" width="380" /> | <img src="labs/3d-model/renders/shot_topdown.png" alt="NF-01 3D Top-Down" width="380" /> |

### Schematic, Faceplate & DJ Console UI (F13)

<p align="center">
  <img src="assets/concept-hardware-schematic.svg" alt="NULLFUNK NF-01 Hardware Schematic" width="760" />
</p>

<p align="center">
  <img src="assets/ui-radio-faceplate.svg" alt="NULLFUNK NF-01 Radio Faceplate UI" width="760" />
</p>

<p align="center">
  <img src="assets/ui-dj-console.svg" alt="NULLFUNK NF-01 Autonomous DJ Console UI" width="760" />
</p>

---

## 3-Layer MCP Architecture

Instead of cramming LLM HTTP clients and world logic inside the audio engine, NULLFUNK NF-01 separates **the instrument** (`labs/audio-engine`) from **the station brain** (`labs/radio-director`) across a strict **MCP (Model Context Protocol)** boundary:

```mermaid
flowchart TB
    subgraph L3["Layer 3: Offline Distil Labs SLM (127.0.0.1:8080 / On-Device Android)"]
        SLM["Qwen3-0.6B / Qwen3.5-0.8B / LFM2.5-1.2B GGUF<br/>~160 tokens · 1.9 s Vulkan GPU · Zero Internet"]
    end

    subgraph L2["Layer 2: labs/radio-director (Business Logic & MCP Client)"]
        WORLD["Wasteland WorldState<br/>Time · Weather · Solar Kp · Battery"]
        SCHED["ShowScheduler & Genre Memory<br/>28 Mood Channels · 5-Phase Arc"]
        USER["Survivor Field Log<br/>Synesthetic Vibes, Scenes & AUTO-DJ Shifts"]
        FALLBACK["Deterministic Offline Fallback<br/>(Graceful when llama-server is off)"]
        TRANS["JSON-to-MCP Translator<br/>(DjDirective + WorldState → MCP Calls)"]
        WORLD --> TRANS
        SCHED --> USER
        USER -->|"State + Request"| SLM
        SLM -->|"Raw 16-field DjDirective JSON"| TRANS
        USER -.->|"if offline"| FALLBACK
        FALLBACK -.-> TRANS
    end

    subgraph L1["Layer 1: labs/audio-engine (Pure Safe Rust MCP Server)"]
        MCP["MCP Server: nullfunk-audio-engine<br/>get_radio_state · apply_dj_directive<br/>set_radio_macros · swap_instrument<br/>set_musical_context · set_stem_mix · trigger_transition"]
        SEQ["Endless 28-Genre Procedural Sequencer<br/>Shared Markov Harmony · Polymetric 3/4/5/7 Loops<br/>Walking Jazz Bass · Bill Evans Voicings · Harmonic Drift"]
        DSP["SoundFont2 + ZDF VA Synths + Studio FX Chain<br/>rustysynth (TimGM6mb.sf2) · 24dB ZDF Ladder · PolyBLEP PWM<br/>JP-8000 SuperSaw · Juno BBD Chorus · RE-201 Tape Delay<br/>True-Stereo Dattorro Plate · SSL Bus Comp · Lookahead Limiter"]
        MCP --> SEQ --> DSP
    end

    TRANS ==>|"Stdio JSON-RPC 2.0 (MCP)"| MCP
    DSP --> OUT["Live Stereo Audio (cpal) · Native 28-Genre GUI · Android App"]
```

### Organic Audio DSP & Mastering Signal Chain

```mermaid
flowchart LR
    SEQ["28-Genre Shared-Harmony Sequencer<br/>(Genre Pocket · 8th/16th Swing · Polymetric Drift)"] --> VOICES["SoundFont2 (TimGM6mb.sf2) + ZDF VA Synths + Catmull-Rom WAVs<br/>(24dB Ladder · PWM · 7-Osc SuperSaw · 2-Pair FM Rhodes)"]
    VOICES --> TRACK["Per-Track Chain<br/>(5ms Mute Ramp · Nonlinear SVF · Juno BBD Chorus · Sidechain)"]
    TRACK --> SENDS["180 Hz HPF Sends<br/>(RE-201 Space Echo + 6-Tap ER True-Stereo Dattorro Plate)"]
    TRACK --> BUS["Master Bus<br/>(Macro SVF · Phase-Coherent Tape Wear · Radio Static)"]
    SENDS --> BUS
    BUS --> GLUE["Mastering Polish<br/>(120 Hz Mono Sub · Pultec Tone EQ · SSL Soft-Knee Comp · 2.9ms Lookahead Limiter)"]
```

---

## 28-Genre Sonic Universe (v2 Frequency-Free)

| Family | Genres (`DjDirective.genre`) | Signature Instruments & Feel |
|---|---|---|
| **Atmospheric & Chamber (5)** | `ambient`, `dark-ambient`, `drone`, `classical`, `neo-classical` | SF2 Grand Piano, Cello, Strings, Harp, Pipe Organ, Wine-glasses, beating Reese Drone |
| **Warm & Organic Grooves (7)** | `lofi-hiphop`, `jazz`, `bossa-nova`, `soul-funk`, `reggae-dub`, `downtempo`, `afrobeat` | SF2 Upright Bass, Rhodes EP, Vibraphone, Nylon Guitar, Clavinet, Brass, Organ skank, RE-201 Dub |
| **Club & Electronic (7)** | `berlin-techno`, `minimal-techno`, `dub-techno`, `acid-house`, `house`, `deep-house`, `melodic-techno` | 24 dB/oct ZDF Ladder 303 Acid, 909/808 kits, JP-8000 SuperSaw, Juno BBD Chorus |
| **Retro, Dream & Rock (5)** | `synthwave`, `vaporwave`, `shoegaze`, `post-rock`, `rock` | Juno PWM Pads, DX7 FM Bell, SF2 Overdriven & Steel Guitars, lush wall-of-sound reverb |
| **Bass & Breakbeat (4)** | `trap`, `dubstep`, `drum-and-bass`, `liquid-dnb` | 808 Sub/Snare, notched wobble, 172 BPM rolling breakbeats, lush Rhodes 9ths |

---

## Repository Structure

```text
techno-oligarchs/
├── Cargo.toml                       # Unified Rust workspace (audio-engine, radio-director, wasm, android)
├── README.md                        # Concept, live app screenshots, diagrams, benchmarks & quick start
├── start-nullfunk.sh                # One-command launcher (Vulkan/CPU llama-server + native GUI)
├── ARCHITECTURE.md                  # Multi-target WASM/Android/MCP system architecture & security
├── AGENTS.md                        # Coding-agent rules & canonical JSON contracts
├── SECURITY.md                      # Aikido security audit checklist
├── crates/
│   ├── audio-engine/                # Pure safe Rust 28-genre audio engine (WASM + Android + Desktop)
│   ├── radio-director/              # Pure Rust station brain (WorldState, Scheduler, Fallback, Prompts)
│   ├── nullfunk-wasm/               # Unified wasm-bindgen core (audio-engine + radio-director)
│   └── nullfunk-android/            # Unified Android arm64 JNI bridge (16 KB page-size aligned)
├── packages/
│   ├── wasm-pkg/                    # Compiled release nullfunk_wasm_bg.wasm (708 KB) + JS/TS bindings
│   ├── screen/                      # Shared 2048×448 OLED renderer (5 real modes, 6 palettes, 28 genres, faceplate)
│   └── inference/                   # 4-tier pluggable AI DJ orchestrator (android-native, local-llama, browser, wasm-fallback)
├── apps/
│   ├── web/                         # Final 3D Three.js NF-01 simulation wired two-way to live WASM AudioWorklet
│   └── android/                     # Final Android app hosting the shared @nullfunk/screen faceplate + native Rust/llama.cpp
├── assets/                          # Logos, hardware renders, F13 UI mockups & verified app screenshots
├── distil/                          # Distil Labs "Going Offline" training workspace (v2)
└── labs/                            # Preserved R&D prototypes (audio-engine, radio-director, 3d-model, 3d-viewer, android-app, op1-visuals, visuals)
```

---

## Quick Start

### 1. Build & Test the Unified Rust Workspace & WASM Core

```bash
# Run all 105 workspace tests (audio-engine, radio-director, nullfunk-wasm, nullfunk-android)
cargo test --workspace

# Rebuild the release 708 KB WASM bundle
cargo build --release --target wasm32-unknown-unknown -p nullfunk-wasm
wasm-bindgen --target web --out-dir packages/wasm-pkg \
  target/wasm32-unknown-unknown/release/nullfunk_wasm.wasm
```

### 2. Run the 3D Web Hardware Simulation (`apps/web`)

```bash
# Optional: start local Vulkan/CPU llama-server for ~1.9s AI DJ steering (otherwise WASM offline DJ works automatically)
llama-server -m distil/nullfunk-dj-q4km.gguf --jinja --host 127.0.0.1 --port 8080 \
  --reasoning off -t 4 -c 2048

# Launch the 3D Web simulation (proxies /api/llm -> 127.0.0.1:8080)
cd apps/web
npm install
npm run dev
```

### 3. Build & Install the Android App (`apps/android`)

See [`apps/android/README.md`](apps/android/README.md) for cross-compiling `libnullfunk_android.so`, syncing `packages/screen`, and building the 16 KB-aligned APK:

```bash
cd apps/android
gradle assembleDebug   # optionally prefix with LLAMA_CPP_DIR=/path/to/llama.cpp for on-device GGUF
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

### 2. Download the Fine-Tuned Offline Models (`./distil/download_models.sh`)

Pre-trained **NULLFUNK NF-01 v3 (`Qwen3-0.6B` Compact)** weights are hosted publicly on Hugging Face at **[`imanolgo/nullfunk-dj-v3-qwen3-0.6b`](https://huggingface.co/imanolgo/nullfunk-dj-v3-qwen3-0.6b)** (gitignored locally so the repo stays lightweight). Download both **WebGPU ONNX (`q4f16`, 538 MB)** and **GGUF (`Q4_K_M`, 378 MB)** in one command (uses plain `curl`, zero extra tools needed):

```bash
./distil/download_models.sh          # downloads BOTH WebGPU ONNX + GGUF Q4_K_M
./distil/download_models.sh onnx     # WebGPU ONNX only (for apps/web)
./distil/download_models.sh gguf     # GGUF Q4_K_M only (for Android / wllama / llama-server)
```

*(For desktop GPU accuracy benchmark leader `LFM2.5-1.2B Q4_K_M` or v2 comparisons, see [`distil/BENCHMARKS_V2.md`](distil/BENCHMARKS_V2.md).)*

Then launch **everything in one command** (starts `llama-server` on `127.0.0.1:8080`, opens the native Hardware GUI, and cleanly stops `llama-server` on exit):

```bash
./start-nullfunk.sh          # defaults to 91.3 MHz (Lo-Fi Shelter)
./start-nullfunk.sh 92.8     # or start directly on Jazz (92.8 MHz) / Berlin Techno (94.2 MHz)
```

Or start `llama-server` manually:

```bash
llama-server -m distil/nullfunk-dj.gguf --jinja --host 127.0.0.1 --port 8080 \
  --reasoning off -t 4 -c 2048
```

*(Note: on older `llama.cpp` builds without `--reasoning off`, use `--chat-template-kwargs '{"enable_thinking": false}'`.)*

**Example prompts to type in the GUI DJ box:**
- **Synesthetic vibes:** `salty green`, `spicy berlin`, `fresh and nice`, `velvet rust`, `burnt honey`
- **Emotional scenes:** `It's 3 AM, ash rain on the roof, I can't sleep`, `Solar flare just lit up the sky, sprinting back to the hatch!`, `Remind me of a warm afternoon before the airwaves died`
- **Tactical live edits:** `Stay on this station, drop the drums and leave just the haze`, `Keep this frequency, darken the tone and add heavy cassette wear`
- **Modal color:** `Give me dark E phrygian 303 acid from the reactor basement`, `Smoky late-night D dorian jazz`

### 3. Run NULLFUNK NF-01 End-to-End (Director → MCP → Audio Engine)

```bash
# Inspect wasteland world state, 14 Relic Stations, and 2 Ghost Frequencies
cd labs/radio-director
cargo run -- status

# Direct the live audio-engine with the local fine-tuned 0.8B SLM (requires llama-server above)
cargo run -- direct \
  --prompt "salty green" \
  --engine-bin ../audio-engine/target/release/techno-oligarchs

# Launch the full autonomous radio broadcast over MCP stdio (uses local 0.8B SLM; add --offline-only for heuristic fallback)
cargo run -- run \
  --engine-bin ../audio-engine/target/release/techno-oligarchs
```

---

## Live Offline Benchmarks — v2 28-Genre Models (16-Field Frequency-Free)

Measured 100% offline (zero internet) across **24 diverse v2 prompts** (6 synesthetic 2–3 word vibes, 6 emotional survivor scenes, 4 tactical single-channel edits, 4 explicit genre/modal requests, 4 `AUTO-DJ SHIFT` transitions) on **Intel i7-10710U (4 threads) + NVIDIA GTX 1650 Max-Q (Vulkan)**. Full raw data and platform analysis: [`distil/BENCHMARKS_V2.md`](distil/BENCHMARKS_V2.md) · [`tools/benchmark_v2_models.py`](tools/benchmark_v2_models.py).

| Model (`v2` GGUF) | Size | GPU Speed (p50) | CPU Speed (p50) | Strict 16-Field / No-Jargon / BPM | Explicit Constraints | Best Target |
|---|---:|---:|---:|---|---|---|
| **`LFM2.5-1.2B` (`Q4_K_M`)** | 697 MB | **99.9 tok/s (`2.05 s`)** | 24.3 tok/s (`12.75 s`) | **24/24 · 24/24 · 24/24 (100%)** | **8/8 (100%)** | **Desktop GPU (`llama-server`)** |
| `LFM2.5-1.2B` (`Q8_0`) | 1189 MB | 63.2 tok/s (`3.17 s`) | 15.7 tok/s (`18.93 s`) | 23/24 · 24/24 · 24/24 | **8/8 (100%)** | High-VRAM Desktop |
| **`Qwen3.5-0.8B` (`Q4_K_M`)** | **510 MB** | **97.8 tok/s (`1.69 s`)** | **29.1 tok/s (`5.92 s`)** | **24/24 · 24/24** · 22/24 | 6/8 (75%) | **Android ARM64 / CPU / Browser `wllama`** |
| `Qwen3.5-0.8B` (`Q8_0`) | 774 MB | 73.5 tok/s (`2.23 s`) | 21.4 tok/s (`7.81 s`) | **24/24 · 24/24 · 24/24 (100%)** | 7/8 (88%) | Highest Genre Diversity (15/24) |
| **`Qwen3-0.6B` (`Q4_K_M`)** | **378 MB** | **118.5 tok/s (`1.38 s`)** | 28.2 tok/s (`6.23 s`) | **24/24** · 23/24 · 22/24 | 4/8 (50%) | **Browser WebGPU ONNX / Sub-400 MB** |
| `Qwen3-0.6B` (`Q8_0`) | 610 MB | 89.3 tok/s (`1.82 s`) | 21.8 tok/s (`7.97 s`) | **24/24 · 24/24** · 23/24 | 4/8 (50%) | Dense Transformer Baseline |

**Platform Picks:**
- **Desktop / Local `llama-server` (GPU):** **`LFM2.5-1.2B Q4_K_M`** (`distil/nullfunk-dj.gguf`) — **100% across every accuracy metric** (including modal keys & tactical edits) at `2.05 s` p50 on GTX 1650.
- **Android (`apps/android`) & CPU-Only Laptops:** **`Qwen3.5-0.8B Q4_K_M`** (`distil/nullfunk-dj-q4km.gguf`) — **fastest end-to-end CPU latency (`5.92 s` p50, 2.15× faster than LFM2.5 on CPU)**, compact 510 MB footprint, `24/24` strict JSON & zero jargon.
- **Pure In-Browser WebGPU (ONNX / WebLLM):** **`Qwen3-0.6B Q4_K_M`** (378 MB) — smallest download and the only standard dense-attention transformer in the lineup (compatible with `@huggingface/transformers` WebGPU ONNX; `Qwen3.5` and `LFM2.5` target `llama.cpp` / `wllama`).

### Real Sample Outputs from `LFM2.5-1.2B Q4_K_M` (v2, 100% Offline)

| Input Request | Output Genre, Tempo, Key & Callsign | In-World `dj_log` |
|---|---|---|
| `"salty green"` | `downtempo` · `84 BPM` · `D dorian` · `BRINE & MOSS RELAY` | *"Ash rain tapping on the salt-crusted dish tonight. Moss is creeping up the seawall, turning the concrete green. Stay dry out there, friend."* |
| `"spicy berlin"` | `berlin-techno` · `136 BPM` · `E phrygian` · `SPREE BUNKER 09` | *"Clear sky over the concrete ruins tonight. Found a hot brick stove in the bunker—letting the heat and a little chili spice wake the concrete up."* |
| `"It's 3 AM, ash rain on the roof, I can't sleep"` | `ambient` · `68 BPM` · `F minor` · `NF-01 // ASH ROOFTOP` | *"Ash rain's tapping on the tin roof while the clock ticks past 3. Letting the night air drift over the vents—rest easy, I'll keep the dial warm."* |
| `"Solar flare just lit up the sky, sprinting back to the hatch!"` | `drum-and-bass` · `172 BPM` · `E minor` · `CORONA RELAY 09` | *"Sky just turned blinding white over the ridge. Keep your head down and sprint for the iron hatch—I'll hold the beacon open till you clear the blast door."* |
| `"Stay on this station, drop the drums and leave just the haze"` | `dub-techno` · `114 BPM` · `F minor` *(preserved genre, muted `drums`)* | *"Ash rain tapping on the skylight. Pulling the pulse back so the haze can hang over the bunker a little longer. Stay dry out there."* |
| `"Give me dark E phrygian 303 acid from the reactor basement"` | `acid-house` · `128 BPM` · `E phrygian` · `REACTOR-303 // SUBLEVEL HAZE` | *"Clear sky above the hatch, but the cellar pipes are singing low and wet. Pulling cold current from the reactor core for you. Stay warm down there."* |

### 4. Generate Teacher Training Samples for Distil Labs

Use [`distil/generate_teacher_samples.py`](distil/generate_teacher_samples.py) to expand the 22 hand-crafted seeds in `distil/dj_train.jsonl` into a validated teacher dataset ready for Distil Labs fine-tuning:

```bash
# Option A: Instant 100% offline persona-crafted teacher dataset (120 validated rows)
python3 distil/generate_teacher_samples.py --provider local-synth --count 120 --out distil/teacher_samples.jsonl

# Option B: Generate with Gemini teacher (uses GEMINI_API_KEY from env / .env)
python3 distil/generate_teacher_samples.py --provider gemini --count 200 --out distil/teacher_samples.jsonl

# Option C: Generate with any OpenAI-compatible teacher (OpenRouter, GLM, local llama-server)
TEACHER_API_URL=http://127.0.0.1:8080/v1/chat/completions \
TEACHER_MODEL=qwen3.5-2b \
python3 distil/generate_teacher_samples.py --provider openai-compat --count 200 --out distil/teacher_samples.jsonl
```

Every generated row is validated against the exact 17-field `DjDirective` bounds, canonical 14-station band map, `State: ...\nRequest: ...` prompt format, and an anti-DSP-jargon check on `dj_log`.

### 5. Speed-First Compact v3 Pipeline (`Qwen3-0.6B` → ONNX `q4f16` WebGPU + GGUF `Q4_K_M`)

For ultra-fast **in-browser WebGPU (`@huggingface/transformers`)** and **Android ARM64 CPU** inference, NULLFUNK NF-01 includes a backwards-compatible **compact v3 wire schema** (`crates/audio-engine/src/schema.rs` & `crates/radio-director/src/schema.rs` accept both verbose v2 keys and minified v3 keys `s,l,g,b,k,e,m,fm,fc,fr,rs,tw,dm,rm,tb` + optional `mr` with `lp|hp|bp|nt` filter aliases):

- **~2.2× fewer output tokens:** `~73 tokens` vs `~160 tokens` in v2 (`~215-token` system prompt vs `~510 tokens`).
- **3,500-row Gemini teacher generator (`distil/build_dataset_v3.py`):** stratified across all 28 genres (zero train/test overlap), 2× oversampled on modal scales, tactical stem-mute edits, and strict genre-BPM ranges.
- **Training & Export Pipeline:** Follow [`distil/TRAINING_PROMPT.txt`](distil/TRAINING_PROMPT.txt) with [`distil/config_v3_qwen3_0.6b.yaml`](distil/config_v3_qwen3_0.6b.yaml), then run [`distil/export_onnx_q4f16.sh`](distil/export_onnx_q4f16.sh) to emit **both**:
  - `distil/models/onnx-qwen3-0.6b-v3/` (`onnx/model_q4f16.onnx` for 100% offline WebGPU in `apps/web`), and
  - `distil/nullfunk-dj-v3-qwen3-0.6b-q4.gguf` (~378 MB for Android `libllama_android.so` & Browser `wllama`).

```bash
# Generate the 3,500-row compact v3 dataset bundle with Gemini teacher
python3 distil/build_dataset_v3.py --provider gemini --gemini-model gemini-4-neon --count 3500 --test-count 300 --workers 12

# Export merged Distil Labs Qwen3-0.6B HF checkpoint -> ONNX q4f16 (WebGPU) + GGUF Q4_K_M (Android/WASM)
LLAMA_CPP_DIR=/path/to/llama.cpp ./distil/export_onnx_q4f16.sh ./merged-v3-qwen3-0.6b v3
```

---

## Partner Technologies Used (5 Partners)

| Partner | Role in NULLFUNK NF-01 | Track / Side Challenge |
|---|---|---|
| **Distil Labs** | Synthetic data generation, LLM-as-a-judge validation, and LoRA fine-tuning of `Qwen3.5-0.8B` into a <250 ms offline Autonomous Radio Director. | **Main Track:** *Going Offline* |
| **Google DeepMind (Gemini & Antigravity)** | Core engineering + live Gemini teacher generation and online hybrid DJ benchmarking. | **Side Challenge:** *Best use of Gemini* |
| **Tavily** | Real-time music theory & genre production research grounding style briefs. | **Side Challenge:** *Best use of Tavily* |
| **F13** | Hardware concept renders, faceplate/console UI mockups, and station artwork. | **Partner Tech** |
| **Aikido** | Automated SAST, Cargo/Python dependency vulnerability scanning, and secret detection (`SECURITY.md`). | **Side Challenge:** *Most Secure Build* |

---

## Team `techno-oligarchs`

- **Authors:** [Victor Diaz](https://github.com/victordiaz) & [Imanol Gomez](https://github.com/ImanolGo)

Built with Rust, Distil Labs, Google Antigravity + Gemini, Tavily, F13, and Aikido at **BIG BERLIN HACK 2026**.
