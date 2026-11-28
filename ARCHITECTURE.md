# NULLFUNK NF-01 — System Architecture

> *"The airwaves are dead. The radio plays on."*  
> **Project:** **NULLFUNK NF-01** · **Team:** `techno-oligarchs` · **BIG BERLIN HACK (Nov 28–29, 2026)**

---

## 1. Vision & Brand: WALL-E Meets Teenage Engineering

**NULLFUNK NF-01** is a **100% offline, post-apocalyptic autonomous radio-synth**.

Imagine a weathered, field-engineered portable FM receiver and modular synthesizer left running in a concrete bunker decades after the broadcast towers went silent. Its industrial design blends the tactile, minimalist precision of **Teenage Engineering** (knurled aluminum frequency dial, crisp monochrome OLED readout, color-coded transport keys) with the scuffed, sun-bleached warmth of **WALL-E** (dust-worn casing, tape flutter, crackling RF static between stations).

There are no radio towers left—yet when you turn the FM dial across **87.5 – 108.0 MHz**, every frequency comes alive with endless, never-repeating music. Inside the box:
1. A **pure safe Rust procedural audio engine** (`#![forbid(unsafe_code)]`) that synthesizes drums, bass, chords, pads, arps, leads, and dub stabs in real time forever—never looping the same 4 bars twice.
2. A **local Distil Labs fine-tuned Small Language Model** (`Qwen3.5-0.8B` / `Qwen3.5-2B` via `llama-server`) acting as an **Autonomous Radio Station DJ** that responds to listener mood/scene prompts and periodically triggers `AUTO-DJ SHIFT` transitions in **<300 ms on laptop CPU**, with zero internet connectivity.

---

## 2. Unified Multi-Target Architecture (WASM + Web 3D + Android + Desktop)

NULLFUNK NF-01 compiles a **single Rust core workspace** (`crates/`) and a **single shared OLED screen & inference layer** (`packages/`) into both the **3D Web hardware simulation** (`apps/web`) and the **native Android pocket device** (`apps/android`):

```mermaid
flowchart TB
    subgraph RUST["Unified Rust Workspace (crates/ · #![forbid(unsafe_code)])"]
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
        SCR["@nullfunk/screen<br/>2048×448 OLED Renderer · 5 Real Modes<br/>Wireframe · OP-1 Rig · Spectrum · Topo Scan · Phosphor<br/>Live ModelActivity Beacon · 6 NF-01 Palettes"]
        INF["@nullfunk/inference<br/>4-Tier Pluggable Orchestrator<br/>android-native → local-llama → browser → wasm-fallback"]
    end

    subgraph WEB["apps/web — 3D Hardware Simulation"]
        AW["Web Audio AudioWorklet<br/>(Stereo Ring Buffer + Async TimGM6mb.sf2)"]
        R3F["Three.js / R3F Baked Cycles Scene<br/>Live CanvasTexture on Radio_LiveScreen<br/>2-Way 3D Knobs/Keys + NF-01 Control Console"]
        WASM --> AW --> R3F
        SCR --> R3F
        INF --> AW
    end

    subgraph ANDROID["apps/android — Pocket Hardware ('The Real Thing')"]
        AT["Android AudioTrack (44.1 kHz Stereo Float)"]
        LLAMA["libllama_android.so (On-Device llama.cpp GGUF)"]
        WV["Offline WebViewAssetLoader<br/>Shared @nullfunk/screen Faceplate + getModelState()"]
        ANDR --> AT
        ANDR --> WV
        LLAMA --> WV
        SCR --> WV
    end
```

### Shared OLED Visual Language (`@nullfunk/screen`)
Both the 3D radio's virtual screen (`apps/web`) and the Android faceplate (`apps/android`) render the exact same `2048×448` Canvas pipeline with 5 real, audio-reactive modes:
1. **`Wireframe`** *(default)* — Embedded 3D perspective-projected wireframe terrain/waveform mesh displaced by live audio + L/R VU bars + Genre/BPM/Key oscilloscope + live AI Director & thinking console.
2. **`OP-1 Rig`** — Audio-reactive dual magnetic tape reels (`tape_wear`, BPM), ballistic analog VU meter, pulsing speaker cone, and mini-wireframe inset.
3. **`Spectrum`** — Real 48-band DFT frequency analyzer with peak hold + mini-wireframe inset.
4. **`Topo Scan`** — Real Marching-Squares iso-contour topographic radar + 8×8 audio-reactive scan grid.
5. **`Phosphor`** — Real XY Lissajous oscilloscope with phosphor persistence trails.

### Live AI Model Activity Telemetry (`ModelActivity`)
Every inference phase (`idle`, `loading`, `ready`, `thinking`, `generating`, `applying`, `fallback`, `error`) propagates with `backend`, `modelName`, `detail`, `startedAtMs`, and `lastLatencyMs` to:
- The **virtual 2048×448 OLED screen** (top beacon + animated thinking console),
- The **Web 3D GUI** header & Survivor Field Log bar, and
- The **Android faceplate** status strip via `NullfunkAndroid.getModelState()`.

### 4-Tier Inference Strategy (`@nullfunk/inference`)
- **Tier 1 (`android-native`):** On-device `llama.cpp` (`libllama_android.so`) running `Qwen3.5-0.8B` GGUF natively on ARM64.
- **Tier 2 (`local-llama`):** Local `llama-server` (`127.0.0.1:8080`, proxied via `/api/llm` in Vite) running `Qwen3.5-0.8B` at ~1.9s on Vulkan GPU.
- **Tier 3 (`browser-gguf` / `browser-onnx`):** Optional in-browser local inference (`@wllama/wllama` for GGUF, or `@huggingface/transformers` WebGPU ONNX for standard-attention `Qwen3-0.6B`; note that `Qwen3.5`'s hybrid Gated DeltaNet SSM architecture targets `llama.cpp` / `wllama` rather than ONNX).
- **Tier 4 (`wasm-fallback`):** Instant 0ms `crates/radio-director` offline heuristic engine compiled directly into `nullfunk-wasm` and `nullfunk-android`.

---

## 2b. Core Offline Signal Pipeline

```text
                ┌──────────────────────────────────────────────────────────┐
                │        OPTIONAL ONLINE ENRICHMENT & PREP LAYER           │
                │   (Never required at runtime — 100% offline capable)     │
                │                                                          │
                │  • Distil Labs Cloud ──► Synthgen + LoRA Train -> GGUF   │
                │  • Tavily Search ──────► Music theory / genre grounding  │
                │  • Google Gemini ──────► Teacher baseline & hybrid DJ    │
                │  • F13 Espresso ───────► Hardware renders & UI visuals   │
                │  • Aikido Security ────► SAST, deps & secrets audit      │
                └────────────────────────────┬─────────────────────────────┘
                                             │ Q4_K_M GGUF (~520 MB – 1.2 GB)
                                             ▼
┌──────────────────────────────────────────────────────────────────────────────────────┐
│                       100% OFFLINE RUNTIME (NULLFUNK NF-01)                          │
│                                                                                      │
│  ┌─────────────────────────┐          ┌──────────────────────────────────────────┐   │
│  │  Control Surfaces       │          │   Local Distil Labs DJ SLM               │   │
│  │  • Hardware/Web FM Dial │──prompt─►│   llama-server (127.0.0.1:8080)          │   │
│  │  • Listener Chat / CLI  │          │   Qwen3.5-0.8B / Qwen3.5-2B (GGUF)       │   │
│  │  • AUTO-DJ Shift Timer  │          │   ~150 tokens  |  <300 ms CPU latency    │   │
│  │  • MCP Server (17 tools)│          └────────────────────┬─────────────────────┘   │
│  └────────────┬────────────┘                               │ Raw JSON DjDirective    │
│               │ Direct dial tune                           ▼                         │
│               │                           ┌──────────────────────────────────────┐   │
│               │                           │  Schema Validator & Safety Clamper   │   │
│               │                           │  src/schema.rs::DjDirective          │   │
│               │                           │  Strict bounds · Zero panics         │   │
│               │                           └────────────────┬─────────────────────┘   │
│               ▼                                            ▼                         │
│  ┌───────────────────────────────────────────────────────────────────────────────┐   │
│  │                  ENDLESS PROCEDURAL RUST AUDIO ENGINE                         │   │
│  │                                                                               │   │
│  │  ┌────────────────────────┐   ┌───────────────────────────────────────────┐   │   │
│  │  │ Frequency Dial Map     │   │ Procedural Sequencer & Mutator            │   │   │
│  │  │ 87.5 – 108.0 MHz       │──►│ • 14 Genre Profiles (Rhythm + Harmony)    │   │   │
│  │  │ 14 Wasteland Stations  │   │ • Bar-Quantized Smooth Transitions (1–8b) │   │   │
│  │  │ Inter-Station Static   │   │ • Controlled Mutation Rate (0.0 – 1.0)    │   │   │
│  │  └────────────────────────┘   │ • Role Muting (drums/bass/chords/pad/...) │   │   │
│  │                               └─────────────────────┬─────────────────────┘   │   │
│  │                                                     ▼                         │   │
│  │  ┌────────────────────────────────────────────────────────────────────────┐   │   │
│  │  │ Polyphonic Synth + Post-Apocalyptic Radio DSP Chain                    │   │   │
│  │  │  7-Role Synth Voices ──► Multi-Mode Filter (LP/HP/BP/Notch + Reso)     │   │   │
│  │  │                     ──► Tape Wear (Wow/Flutter + Analog Saturation)    │   │   │
│  │  │                     ──► Dub Delay + Cavernous Reverb                   │   │   │
│  │  │                     ──► Radio Static & RF Crackle Bed                  │   │   │
│  │  └──────────────────────────────────────┬─────────────────────────────────┘   │   │
│  └─────────────────────────────────────────┼─────────────────────────────────────┘   │
│                                            ▼                                         │
│                     Live Stereo Audio (cpal) · Virtual MIDI · .mid/.wav              │
└──────────────────────────────────────────────────────────────────────────────────────┘
```

---

## 3. Why Endless Procedural Engine + Tiny DJ SLM Beats Raw LLM MIDI

Earlier prototypes asked a local SLM to emit raw note-by-note 4-bar MIDI JSON (`MusicPattern`). Pivoting to **NULLFUNK NF-01** (`DjDirective` steering a procedural Rust engine) solves every major bottleneck of offline AI music:

| Dimension | Legacy Raw LLM MIDI (`MusicPattern`) | **NULLFUNK NF-01 (`DjDirective` + Procedural Engine)** |
|---|---|---|
| **Output Token Budget** | ~800–1,500 tokens per 4-bar loop | **~150 tokens** per DJ directive |
| **Offline CPU Latency** | 4–12 seconds (awkward dead air) | **<300 ms** on laptop CPU (instant live feel) |
| **Student Model Size** | Needs 2B–4B+ to keep harmony coherent | **`Qwen3.5-0.8B` (~520 MB)** or `Qwen3.5-2B` (~1.2 GB) |
| **Schema Validity** | Fragile at long contexts; easy truncation | **Near-100%** strict JSON reliability |
| **Playback Duration** | Loops the same 4 bars until re-prompted | **Infinite, never-repeating** procedural evolution |
| **Musicality Guarantee** | Model can hallucinate off-key/off-grid notes | Rust engine guarantees scale lock, tight groove, and smooth multi-bar crossfades |
| **Live Radio Feel** | Static file generator | Continuous broadcast with FM dial tuning, static, tape wear, breakdowns, and `AUTO-DJ SHIFT` |

> **Compatibility Note:** `src/schema.rs` and `distil/train.jsonl` retain the legacy `MusicPattern` contract so clip-level MIDI export, DAW MCP tools, and all existing schema tests remain 100% green.

---

## 4. Frequency Band Station Table (`87.5 – 108.0 MHz`)

Tuning the FM dial across the wasteland band locks onto 14 autonomous stations. Between stations, the Radio DSP swells FM white-noise static and RF crackle before snapping into the next broadcast.

| Frequency | Station Callsign | Genre Slug | Typical BPM | Sonic Signature |
|---|---|---|---|---|
| **88.1 MHz** | `DRIFTWOOD 88 // ASH AMBIENT` | `ambient` | 62 – 82 | Lush sustained drones, sparse percussion, heavy reverb |
| **89.7 MHz** | `CONSERVATORY RUIN // CHAMBER FM` | `classical` | 68 – 108 | Melancholic strings & piano voicings, warm tape patina |
| **91.3 MHz** | `RUSTY TAPE // LO-FI SHELTER` | `lofi-hiphop` | 72 – 88 | Dusty Rhodes 7ths, swung boom-bap, heavy cassette wear |
| **92.8 MHz** | `VELVET BUNKER // SMOKE JAZZ` | `jazz` | 88 – 124 | Swung ride, walking bass, warm tube-filtered extensions |
| **94.2 MHz** | `BUNKER 04 // BERLIN DUST` | `berlin-techno` | 128 – 142 | Driving 4/4 rumble, hypnotic 16th bass, resonant sweeps |
| **95.6 MHz** | `SUB-BASEMENT // DUB ECHO` | `dub-techno` | 114 – 124 | Deep sub pulse, soaked tape-delay dub stabs, dark low-pass |
| **97.1 MHz** | `ACID REACTOR // 303 SECTOR` | `acid-house` | 122 – 132 | Squelchy high-resonance 303 basslines, 909 hats & claps |
| **98.5 MHz** | `SOLAR ROOFTOP // WAREHOUSE FM` | `house` | 118 – 128 | Uplifting four-on-the-floor groove, crisp open hi-hats |
| **100.1 MHz** | `HORIZON RELAY // MELODIC PULSE` | `melodic-techno` | 120 – 128 | Rolling minor basslines, emotive arps, cinematic pads |
| **101.7 MHz** | `NEON WASTELAND // OUTRUN 84` | `synthwave` | 100 – 118 | Gated snare on 2 & 4, octave bass, bright retro arpeggios |
| **103.2 MHz** | `IRON BRIDGE // GRIT ROCK` | `rock` | 108 – 138 | Driving backbeat, crunchy chords, high-energy bass |
| **104.8 MHz** | `CONCRETE SUB // 808 TRAP` | `trap` | 132 – 150 | Half-time snare, booming 808 slides, rapid metallic hats |
| **106.3 MHz** | `FAULTLINE // WOBBLE DUB` | `dubstep` | 138 – 144 | Half-time stomp, notched midrange, cavernous sub pressure |
| **107.7 MHz** | `SOLAR FLARE // BREAKCORE DNB` | `drum-and-bass` | 168 – 178 | Frantic two-step breakbeats, rolling reese bass, RF spikes |

---

## 5. Dual Canonical JSON Contracts (`src/schema.rs`)

### Primary Contract: `DjDirective` (Autonomous Radio DJ)
Used by the Distil Labs DJ SLM (`distil/dj_train.jsonl`, `distil/job_description.json`, `distil/config.yaml`):
- **17 strictly typed fields**: `station_name` (<=64 chars), `dj_log` (<=200 chars), `genre` (14-value enum), `frequency_mhz` (`87.5..=108.0`), `bpm` (`55..=180`), `key`, `energy` (`0.0..=1.0`), `mutation_rate` (`0.0..=1.0`), `filter_mode` (`low_pass | high_pass | band_pass | notch`), `filter_cutoff` (`80.0..=18000.0`), `filter_resonance` (`0.0..=0.85`), `radio_static` (`0.0..=1.0`), `tape_wear` (`0.0..=1.0`), `delay_mix` (`0.0..=1.0`), `reverb_mix` (`0.0..=1.0`), `transition_bars` (`1..=8`), `muted_roles` (subset of `drums | bass | chords | pad | arp | lead | dub-stab`).

### Secondary / Legacy Contract: `MusicPattern` (Clip & MIDI Export)
Used for deterministic MIDI clip authoring, `.mid` export, and DAW MCP tools (`distil/train.jsonl` preserved untouched).

---

## 6. Security & Offline Guarantees (Aikido)

1. **Zero Unsafe Rust:** `#![forbid(unsafe_code)]` across the audio engine and CLI.
2. **Untrusted LLM Defense-in-Depth:** Every field of `DjDirective` and `MusicPattern` is strictly validated and clamped inside `src/schema.rs` before reaching DSP filters or oscillators—malformed or adversarial model output can never trigger panics, NaN/Inf audio blowups, filter self-oscillation spikes (`filter_resonance <= 0.85`), or DoS loops.
3. **Strict Secret Hygiene:** Zero hardcoded API keys; all optional online keys (`GEMINI_API_KEY`, `TAVILY_API_KEY`, `F13_API_KEY`) load from environment variables (`.env` gitignored).
4. **True Airplane-Mode Operation:** Turning off Wi-Fi/Ethernet leaves the entire radio-synth, procedural engine, Radio DSP, and local Distil Labs DJ (`http://127.0.0.1:8080/v1/chat/completions`) running at 100% capability.
5. **Continuous Verification:** Audited with **Aikido** SAST, dependency, and secret scanning (tracked in `SECURITY.md`).
