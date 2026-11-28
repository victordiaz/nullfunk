# NULLFUNK NF-01 — Offline Autonomous Radio-Synth & Audio Engine

> *"The airwaves are dead. The radio plays on."* — WALL-E meets Teenage Engineering.

This crate is the **100% offline, pure safe Rust (`#![forbid(unsafe_code)]`) real-time audio engine, procedural composition system, MCP server, and hardware GUI** for **NULLFUNK NF-01**, built by team **`techno-oligarchs`** for **BIG BERLIN HACK (Nov 28–29, 2026)**.

---

## Quick Start

```bash
cd labs/audio-engine

# Launch the interactive NF-01 hardware radio GUI (starts on 91.3 MHz RUSTY TAPE // LO-FI SHELTER)
cargo run -- radio

# Run headless endless radio in the terminal (no GUI loaded)
cargo run -- radio --headless --freq 91.3

# Run the headless MCP stdio server for LLM / AI DJ control (never loads GUI)
cargo run -- mcp

# Compile & run a 100% GUI-free binary (zero eframe/egui/Wayland/X11 dependencies!)
cargo build --no-default-features
cargo run --no-default-features -- mcp
cargo run --no-default-features -- radio --headless

# Export an offline deterministic demo (.json + .mid + .wav)
cargo run -- demo --style berlin-techno --out output/smoke

# Run formatting, strict lints, and all unit/integration tests
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

> **GUI Shortcuts**: Press **`1`** (`01 FACEPLATE`), **`2`** (`02 DJ CONSOLE`), or **`3`** (`03 JAM & STEPS`) anytime you aren't typing in a prompt box.

---

## Headless & MCP Server Mode (Zero GUI)

The audio engine supports **two levels of headless operation** so AI agents (`labs/radio-director`), MCP clients, containers, and servers can run it with zero display dependencies:

1. **Runtime Headless (default build)**:
   - `cargo run -- mcp` — launches the JSON-RPC 2.0 MCP stdio server with live `cpal` audio (never initializes `eframe`/`egui` or opens a window). Pass `--no-audio` for pure headless CI/testing.
   - `cargo run -- radio --headless [--freq 91.3]` — runs the endless autonomous radio directly in the terminal (`Ctrl+C` to stop) without loading any GUI.
   - `cargo run -- live --style lofi-hiphop` — headless terminal jam session with optional `--virtual-midi` or `--midi-port`.
2. **Compile-Time Headless (`--no-default-features`)**:
   - The `gui` Cargo feature (`eframe` / `egui` / Wayland / X11 / OpenGL) is optional and enabled by default (`default = ["gui"]`).
   - Build a lean headless-only binary with:
     ```bash
     cargo build --release --no-default-features
     ./target/release/techno-oligarchs mcp
     ```
   - Ideal for headless Linux servers, Docker containers, or fast MCP-only builds where no windowing system is installed.

---

## Live Screenshots

### 01 · Main Radio-Synth Faceplate
![NULLFUNK NF-01 Main Faceplate](docs/screenshots/nf01-faceplate.png)
*4-section OP-1 OLED (FM dial, twin tape reels, interactive SVF curve, dual-trace live scope), Distil SLM telemetry + speaker matrix, Performance Deck (`FREQ` / `MOOD` / `LAYERS` / `SPACE`, inline `LP`/`HP`/`BP`/`NOTCH` filter mode, `RAIN`/`VINYL`/`NIGHT`/`TAPE` overlays, modal `SCALE` switcher, 1-click studio acoustic `SOUND` hot-swap), DJ ticker, and 8 station presets.*

### 02 · Autonomous AI DJ & Modulation Matrix
![NULLFUNK NF-01 DJ Console](docs/screenshots/nf01-dj-console.png)
*3-column AI DJ console: live `UNIT-07` Auto-DJ transmission log with inference latency (`ms`) and `127.0.0.1:8080` Distil SLM loopback health indicator, vertical stem & overlay mixer with draggable 3D wireframe `LOW`/`MID`/`HIGH` EQ, interactive Energy/Chaos phosphor radar, and 6 rotary DSP encoders.*

### 03 · Live Jam Pads & 16-Step Sequencer
![NULLFUNK NF-01 Jam and Steps](docs/screenshots/nf01-jam-steps.png)
*Per-stem clip editor, instant CC0 acoustic/synth patch selector, and playable live jam pads.*

---

## System & DSP Diagrams

### Real-Time Audio & DSP Signal Chain (`src/engine/live.rs`)

```mermaid
flowchart LR
    subgraph Voices["Multi-Stem Sources (Zero-Alloc Audio Thread)"]
        S1["CC0 Studio Acoustic Sampler<br/>(VCSL WAVs + 0x808 Kits)"]
        S2["Organic Synths<br/>(LoFiKeys, TapePad, GlassPluck, SubDrone)"]
        S3["16-Voice Karplus-Strong Pool<br/>+ Off-Grid AsyncNoteCloud"]
    end

    subgraph TrackFX["Per-Track FX & Continuous LAYERS Crossfade"]
        TFX["Drive -> Bitcrush -> Track SVF + LFO -> Stereo Chorus"]
        LAY["Continuous LAYERS Gain + Sidechain Ducking + Pan"]
    end

    subgraph Sends["Spatial & Atmosphere Bus"]
        DEL["Tempo-Synced Stereo Delay"]
        REV["Dattorro Figure-8 Plate Reverb<br/>+ ShimmerGrain (+1 Oct)"]
        AMB["AmbienceDsp<br/>(Rain / Vinyl / Night)"]
    end

    subgraph Master["Cohesive Master Radio Bus"]
        SVF["Master Cytomic/TPT ZDF SVF<br/>(LP / HP / BP / NOTCH)"]
        TAPE["TapeWearDsp<br/>(Wow / Flutter / Warmth)"]
        STAT["RadioStaticDsp<br/>(Detune Carrier Hiss)"]
        LIM["DC Blocker -> Soft-Knee Limiter -> cpal 1024-Frame Out"]
    end

    S1 & S2 & S3 --> TFX --> LAY
    LAY --> DEL & REV
    LAY & DEL & REV & AMB --> SVF --> TAPE --> STAT --> LIM
```

### Endless Generative & AI DJ / MCP Control Loop

```mermaid
flowchart TD
    USER["Listener / MCP Client / Hardware UI"] -->|Natural Prompt or Macros| ROUTER{"Control Backend"}
    ROUTER -->|Offline Local| SLM["Distil Labs SLM<br/>(Qwen3.5 @ 127.0.0.1:8080)"]
    ROUTER -->|Hybrid Online| GEM["Google Gemini DJ"]
    ROUTER -->|Zero-LLM Fallback| HEUR["directive_from_prompt()<br/>(Mood, Mode, Stems, Instruments)"]
    ROUTER -->|Direct JSON-RPC| MCP["MCP Server (19 Tools)<br/>tune_radio · set_radio_macros<br/>direct_radio_dj · swap_instrument · mutate_radio"]

    SLM & GEM & HEUR --> DIR["Validated & Clamped DjDirective<br/>(src/schema.rs)"]
    DIR & MCP --> STATE["LiveEngine SessionState"]

    subgraph Evolution["Endless Non-Repeating Polymetric Engine"]
        POLY["Coprime Polymetric Loops<br/>(3 / 4 / 5 / 7 Bars per Stem)"]
        HARM["Markov Harmony + Voice Leading<br/>+ Modal Scales (Dorian / Lydian / Phrygian)"]
        EUCL["Euclidean Polyrhythms E(k,n)<br/>+ 8-Bar Acoustic Timbre Rotation"]
        ARC["SectionPhase Arcs<br/>(Drift -> Groove -> Bloom -> Peak -> Breakdown)"]
    end

    STATE <--> POLY & HARM & EUCL & ARC
```

---

## Architecture Overview

```
labs/audio-engine/
├── Cargo.toml
├── samples/                 # 32+ CC0 1.0 studio WAVs (VCSL acoustic + 0x808 drums)
└── src/
    ├── main.rs              # CLI entrypoints: radio, demo, mcp, generate, validate
    ├── schema.rs            # Canonical DjDirective + legacy MusicPattern contracts & clamping
    ├── engine/
    │   ├── live.rs          # Real-time cpal audio loop, Cytomic SVF, Dattorro reverb, Karplus-Strong, overlays
    │   ├── generator.rs     # 14-genre endless engine, Markov harmony, Euclidean rhythms, modal scales
    │   ├── sampler.rs       # WAV loader, root-pitch mapping, normalization, procedural fallback bank
    │   ├── synth.rs         # Offline WAV renderer & stereo PCM encoder
    │   ├── midi.rs          # Standard MIDI File (.mid) encoder
    │   └── midi_in.rs       # Live MIDI input & virtual port controller (midir)
    ├── llm/mod.rs           # Distil SLM loopback (127.0.0.1:8080), Gemini hybrid, & prompt-aware local DJ
    ├── mcp/mod.rs           # JSON-RPC 2.0 MCP server (19 DAW + high-level Radio/Mood tools)
    ├── integrations/        # Optional online helpers (Tavily theory research, F13 SVG cover art)
    └── ui/mod.rs            # Native egui/eframe NF-01 Faceplate, DJ Console, and Jam/Steps views
```

---

## Engineering Progress & Milestones

### 1. Zero-Noise, Zero-Underrun Real-Time DSP Overhaul (`src/engine/live.rs`)
- **Unconditionally Stable Cytomic/TPT ZDF SVF (`StereoSvf`)**: Replaced the unstable Chamberlin SVF with a zero-delay feedback Topology-Preserving Transform filter (`LowPass`, `HighPass`, `BandPass`, `Notch`) with denormal flushing so high cutoff + high resonance never explodes or clicks.
- **Jon Dattorro (1997) Modulated Figure-8 Plate Reverb + Shimmer**: Replaced basic comb filters with a lush modulated plate reverb paired with a `+1 octave` Hann-windowed granular micro-looper (`ShimmerGrain`).
- **Click-Free Modulation & Limiting**: Added fractional linear interpolation to `TrackChorus` and `StereoDelay`, refined analog cassette wow/flutter (`TapeWearDsp`), added transparent soft-knee `soft_limit`, and eliminated per-sample heap allocations on the audio thread.
- **Silent Idle & Cohesive Signal Routing**: Playback-gated `RadioStaticDsp` and `AmbienceDsp` (stopped mode is 100% digital silence), routed rain/vinyl/night overlays **pre-master-filter** so sweeping the SVF cohesively warms the entire broadcast, tuned `cpal` to a `1024`-frame buffer with `[profile.dev] opt-level = 1` (**0 ALSA underruns** verified live).

### 2. Real Studio CC0 Sample Bank & Organic Physical Synthesis (`samples/`, `src/engine/sampler.rs`)
- **Acoustic Studio Instruments (VCSL CC0)**: `upright-piano`, `fm-rhodes`, `concert-harp`, `kenya-kalimba`, `tenor-sax`, `pipe-organ-pad`, `wine-glasses`, `baroque-flute`, `marimba`, `hand-chimes`, `glockenspiel`, `cajon-bass`, `cajon-tap`, `real-shaker`.
- **Vintage Drum Kits (0x808 CC0)**: `kick-909-punch`, `sub-kick-long`, `snare-909`, `clap-909`, `hat-closed`, `hat-open`, `ride-909`, `rimshot`, `rim-505`, `conga-high`, `conga-low`, `maraca-808`, `clave-808`, `snap-808`, `cymbal-909`.
- **Clean WAV Pipeline**: Normalized non-standard RIFF subchunks so every WAV in `samples/` loads cleanly with exact root-pitch mapping and click-free tail fades.
- **Physical & Organic Synths**: Added `AcousticPluck` (16-voice zero-alloc `KarplusString` waveguide pool), `LoFiKeys` (felt hammer transient + stretched partials), `TapePad`, `GlassPluck`, and `SubDrone`.
- **3 Layered Atmospheric Overlays**: Independent continuous `RAIN`, `VINYL`, and `NIGHT` soundscape generators in `AmbienceDsp`.

### 3. Non-Repeating Endless Generative Engine (`src/engine/generator.rs`, `src/engine/live.rs`)
- **14 FM Radio Stations (`87.5–108.0 MHz`)**: From `88.1 ASHES` (Ambient) and `90.9 SPREE RAIN LO-FI` to `92.3 JAZZ`, `93.7 DUB`, `95.1 BUNKER 04 TECHNO`, `97.9 HOUSE`, `99.3 DRIFT`, and `100.7 SYNTH`.
- **True Brian Eno Polymetric Loops**: Each track evolves only when its **own** coprime bar loop completes (`3`, `4`, `5`, or `7` bars), allowing chord progressions and motifs to complete and phase-shift organically for hours.
- **Song-Structure Arcs & Voice Leading**: `SectionPhase` (`Drift` → `Groove` → `Bloom` → `Peak` → `Breakdown`) + `markov_progression` functional harmony + smooth classical/jazz `voice_lead_chord`.
- **Euclidean Rhythms & Modal Scales**: Implemented Bjorklund/Toussaint `euclidean_steps(pulses, steps, rotation)` for organic polyrhythmic micro-percussion and pluck accents, plus full modal support (`minor`, `major`, `dorian`, `phrygian`, `lydian`, `mixolydian`, `pentatonic`) with subtle upper-extension modal borrowing.
- **8-Bar Acoustic Timbre Rotation & Continuous `LAYERS`**: In endless mode on chill/organic stations, the accent stem gently rotates across studio acoustic samples every 8 bars, while `LAYERS` (`overlay_density`) continuously crossfades from an intimate solo bed (`0%`) to a full lush ensemble (`100%`) plus off-grid `AsyncNoteCloud` plucks.

### 4. Prompt-Aware AI DJ & High-Level MCP Radio Control (`src/llm/mod.rs`, `src/mcp/mod.rs`)
- **Dual LLM + Offline Local DJ Steering**: Works with local **Distil Labs SLM** (`http://127.0.0.1:8080/v1/chat/completions`), **Gemini**, or zero-LLM **`directive_from_prompt`** fallback — parsing genre, mood (`dark`/`bright`), space (`vast`/`dry`/`rain`), modal scales (`D dorian`, `F lydian`), muted stems (`no drums`), and live instrument hot-swaps (`baroque flute`, `marimba`, `harp`, `sax`, `kalimba`, `karplus`).
- **5 High-Level Radio MCP Tools** (on top of 14 DAW/MIDI track & clip tools):
  - `tune_radio` — tune by `frequency_mhz` or `genre`
  - `set_radio_macros` — steer `mood`, `space`, `layers`, `rain`, `vinyl`, `night`, `energy`, `mutation_rate`, `tape_wear`, `radio_static`, `endless_mode`
  - `direct_radio_dj` — steer via natural-language `prompt` or canonical `DjDirective` JSON
  - `swap_instrument` — hot-swap any stem to any loaded CC0 acoustic WAV or organic synth
  - `mutate_radio` — trigger immediate generative variation

### 5. Hardware-Inspired NF-01 GUI (`src/ui/mod.rs`)
- **`01 FACEPLATE`**: Rugged gunmetal enclosure with weathered ochre corner armor, 4-section pure-black OP-1 OLED (interactive FM dial, twin wireframe tape reels, draggable SVF filter curve, live dual-trace scope), Distil SLM telemetry + 7×7 speaker matrix, Performance Deck (`FREQ`/`MOOD`/`LAYERS`/`SPACE` encoders, inline `LP`/`HP`/`BP`/`NOTCH` filter mode buttons, `RAIN`/`VINYL`/`NIGHT`/`TAPE` sliders, 1-click `SCALE` mode pills, 1-click acoustic `SOUND` hot-swap), DJ ticker/prompt bar, and 8 station presets.
- **`02 DJ CONSOLE`**: 3-column Autonomous AI DJ & Modulation Matrix with live inference latency (`ms`), live `127.0.0.1:8080` loopback health probe, vertical stem + overlay mixer, draggable 3D wireframe `LOW`/`MID`/`HIGH` EQ, interactive Energy/Chaos phosphor radar, and 6 rotary DSP encoders.
- **`03 JAM & STEPS`**: Full clip/step sequencer & track inspector for live jamming and MIDI/WAV export.

---

## Verification & Quality Gates

- `#![forbid(unsafe_code)]` enforced crate-wide; all untrusted LLM/MCP values validated and clamped.
- **36/36 automated tests passing**, covering:
  - `DjDirective` & `MusicPattern` schema validation and `distil/train.jsonl` contract checks
  - Cytomic SVF stability, Dattorro plate + Karplus-Strong bounds, zero-idle-static silence, and click-free radio static
  - All 14 genres, Euclidean rhythm distribution, modal scale parsing, and non-repeating bar evolution
  - Full JSON-RPC MCP session + high-level radio/mood/swap tool flow
