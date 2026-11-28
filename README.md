<p align="center">
  <img src="assets/logo.svg" alt="TAKTWERK Logo" width="520" />
</p>

# TAKTWERK — Offline Real-Time AI DAW, Synth, Sampler & MCP Engine

> **BIG BERLIN HACK** (Nov 28–29, 2026 · Berlin, Germany)  
> **Project:** **Taktwerk** · **Team:** `techno-oligarchs`  
> **Main Track:** Distil Labs — *Going Offline*  
> **Side Challenges:** Best use of Gemini (Google DeepMind) · Best use of Tavily · Most Secure Build (Aikido) · Visuals with F13

**Taktwerk** is an **offline-first, Ableton Live-inspired real-time AI audio engine, synthesizer, sampler, and MCP server** written in pure safe **Rust** (`#![forbid(unsafe_code)]`).  
Control live multi-track sessions, launch bar-quantized clips, automate resonant filters & dub delay, trigger polyphonic synths or WAV samples, connect hardware/virtual MIDI controllers, and compose new tracks with a local **Distil Labs** fine-tuned SLM (`llama-server`) or **Gemini + Tavily + F13** — all from **MCP** or the CLI.

---

## Architecture

```text
                        ┌──────────────────────────────────────────────┐
                        │   ONLINE PREP & ENRICHMENT (Optional)        │
                        │                                              │
                        │  Tavily API ──► Genre theory, BPM, scales    │
                        │  Distil Labs ──► Synthetic data + SLM train  │
                        │  F13 API ─────► Precision style cover art    │
                        │  Gemini API ──► Teacher baseline / live mode │
                        └──────────────────────┬───────────────────────┘
                                               │ GGUF weights (Q4_K_M / Q8_0)
                                               ▼
┌──────────────────────────────────────────────────────────────────────────────┐
│                     100% OFFLINE RUNTIME (Laptop · Rust)                     │
│                                                                              │
│  Prompt / Style / Mood                                                       │
│         │                                                                    │
│         ▼                                                                    │
│  ┌──────────────────────┐    Strict JSON     ┌────────────────────────────┐  │
│  │ Local llama-server   │ ─────────────────► │ Rust MIDI Engine           │  │
│  │ (Distil Labs SLM     │  MusicPattern      │  • Schema Validator        │  │
│  │  0.8B–4B GGUF)       │                    │  • Polyphonic Synth / DSP  │  │
│  └──────────────────────┘                    │  • Real-Time Sequencer     │  │
│                                              │  • Standard .mid Exporter  │  │
│                                              └─────────────┬──────────────┘  │
│                                                            │                 │
│                                                            ▼                 │
│                                                Live Audio / MIDI Out / .mid  │
└──────────────────────────────────────────────────────────────────────────────┘
```

---

## Partner Technologies Used (5 Partners)

| Partner | Role in Project | Track / Side Challenge |
|---|---|---|
| **Distil Labs** | Synthetic data generation, LLM-as-a-judge validation, and fine-tuning a compact 2B–4B SLM to output strict multi-track MIDI JSON offline on-device. | **Main Track:** *Going Offline* |
| **Google DeepMind (Gemini & Antigravity)** | Core engineering with Google Antigravity + Gemini; live Gemini integration for online teacher benchmarking and hybrid musical arrangement mode. | **Side Challenge:** *Best use of Gemini* |
| **Tavily** | Real-time search & web extraction of music theory, chord progressions, drum patterns, and genre conventions to ground style prompts and seed training data. | **Side Challenge:** *Best use of Tavily* |
| **F13** | Precision visual generation for dynamic track artwork, genre covers, and visual identity assets. | **Partner Tech** |
| **Aikido** | Automated SAST, dependency/crate vulnerability scanning, and secret detection across the Rust + Python codebase prior to submission. | **Side Challenge:** *Most Secure Build* |

---

## Key Features

- **100% Offline Real-Time MIDI Generation:** Runs a Distil Labs fine-tuned SLM locally via `llama-server` (`Q4_K_M` / `Q8_0` GGUF) with zero internet connectivity required during live demos.
- **Strict Musical JSON Contract:** Every model output is validated against a typed Rust schema (`src/schema.rs`) guaranteeing valid MIDI pitches (`0–127`), velocities (`1–127`), bar quantization, BPM, key/scale, and multi-track structure (`drums`, `bass`, `chords`, `lead`).
- **Rust Music Engine:** Fast, memory-safe Rust engine supporting standard MIDI (`.mid`) export, real-time polyphonic synthesis, and deterministic pattern playback.
- **Live Style Research (Tavily):** Query any genre or subgenre (e.g., *"90s Detroit Electro"* or *"Bossa Nova"*) to extract authentic BPM, scales, rhythmic signatures, and instrumentation.
- **Precision Visuals (F13):** Generate matching cover artwork for each composed track or style preset.
- **Security-Audited (Aikido):** Zero hardcoded credentials, strict input validation, audited Cargo/Python dependencies, documented in `SECURITY.md`.

---

## Repository Structure

```text
techno-oligarchs/
├── README.md                 # Project overview, setup & jury documentation
├── PLAN.md                   # Weekend execution plan & task split (Sat–Sun 14:00 CET)
├── AGENTS.md                 # Coding-agent instructions (Antigravity / OpenCode / Claude)
├── SECURITY.md               # Aikido security audit checklist & findings log
├── Cargo.toml                # Rust crate manifest
├── .env.example              # Environment variable template
├── agents/                   # Role-specific agent prompts for parallel work
│   ├── rust-engine.md        # Rust MIDI/synth engine specialist
│   ├── distil-trainer.md     # Distil Labs dataset, training & GGUF specialist
│   └── integrations-qa.md    # Tavily, Gemini, F13, Aikido & demo specialist
├── distil/                   # Distil Labs "Going Offline" training workspace
│   ├── use-case.md           # Phase 1 task spec & hardware constraints
│   ├── config.yaml           # Hackathon fast-config (teacher, mutators, validator)
│   ├── job_description.json  # System prompt, synthgen & judge rubric
│   └── train.jsonl           # Seed MIDI pattern examples
└── src/                      # Rust music engine & partner integrations
    ├── main.rs               # CLI entrypoint
    ├── schema.rs             # Canonical MusicPattern MIDI JSON contract
    ├── engine/
    │   ├── mod.rs
    │   ├── midi.rs           # Standard MIDI File (.mid) encoder
    │   └── synth.rs          # Polyphonic software synthesizer / WAV renderer
    ├── llm/
    │   └── mod.rs            # Offline llama-server & online Gemini clients
    └── integrations/
        ├── mod.rs
        ├── tavily.rs         # Tavily music style research client
        └── f13.rs            # F13 precision cover art client
```

---

## Quick Start

### 1. Prerequisites

- **Rust** (`rustup` / `cargo` 1.80+)
- **llama.cpp** (`llama-server` & `llama-quantize`) for offline SLM inference
- **Distil CLI** (`curl -fsSL https://cli-assets.distillabs.ai/install.sh | sh`) for training
- **Python 3.11+** (only for LoRA merge & GGUF conversion)

### 2. Environment Setup

```bash
cp .env.example .env
# Fill in optional online keys (TAVILY_API_KEY, GEMINI_API_KEY, F13_API_KEY).
# Offline inference via llama-server needs NO API keys.
```

### 3. Build & Test the Rust Engine

```bash
cargo build --release
cargo test
```

### 4. Run the Live Ableton-Style MCP Server (Audio + Virtual MIDI)

```bash
# Start live stereo audio engine + virtual MIDI port controlled via stdio MCP (JSON-RPC 2.0)
cargo run -- mcp --virtual-midi

# Or jam directly in the terminal with built-in presets:
cargo run -- live --style berlin-techno --virtual-midi
```

Connect `taktwerk` to any MCP client (Antigravity, Claude Desktop, OpenCode, MCP Inspector) with command `cargo` and args `["run", "--quiet", "--", "mcp", "--virtual-midi"]`.  
**17 MCP tools** are exposed: `get_session_state`, `transport`, `load_preset`, `load_pattern`, `generate_live`, `create_track`, `update_track`, `delete_track`, `create_clip`, `launch_clip`, `trigger_note`, `load_sample`, `list_samples`, `midi_control`, `export_session`, `research_style` (Tavily), and `generate_cover_art` (F13).

### 5. Generate a Demo MIDI + WAV Immediately (Built-In Preset)

```bash
cargo run -- demo --style "berlin-techno" --out output/berlin_techno
# Writes output/berlin_techno.mid and output/berlin_techno.wav
```

### 5. Run with Your Offline Distil Labs SLM

Start `llama-server` with the quantized GGUF model exported from Distil Labs:

```bash
llama-server -m distil/midi-slm.gguf --jinja --port 8080 \
  --chat-template-kwargs '{"enable_thinking": false}'
```

Then generate music 100% offline:

```bash
cargo run -- generate \
  --prompt "Dark Berlin warehouse techno, 134 BPM, F minor, driving 16th-note acid bass" \
  --backend offline \
  --out output/live_offline
```

### 6. Optional Online Modes (Gemini / Tavily / F13)

```bash
# Research a new style via Tavily
cargo run -- research-style "Japanese City Pop"

# Compare against Gemini (online teacher / hybrid mode)
cargo run -- generate \
  --prompt "Dreamy synthwave in A minor, 108 BPM" \
  --backend gemini \
  --out output/gemini_synthwave

# Generate matching cover art via F13
cargo run -- cover-art \
  --prompt "Dark Berlin warehouse techno, minimal geometric brutalist album cover" \
  --out output/cover.png
```

---

## Distil Labs Model & Benchmarks

See [`distil/use-case.md`](distil/use-case.md) and [`distil/config.yaml`](distil/config.yaml) for the complete training configuration.

| Model | Size (Quant) | Format Valid % | Musicality Judge Score | Latency (Laptop) | Offline? |
|---|---|---|---|---|---|
| Teacher (`zai.glm-5.3-low-thinking`) | Cloud | _TBD_ | _TBD_ | _TBD_ | No |
| Gemini Baseline | Cloud | _TBD_ | _TBD_ | _TBD_ | No |
| **Distil SLM Iter 1** (`Qwen3.5-2B`) | ~1.2 GB (`Q4_K_M`) | _TBD_ | _TBD_ | _TBD_ | **Yes** |
| **Distil SLM Final** (`Qwen3.5-2B/4B`) | _TBD_ | _TBD_ | _TBD_ | _TBD_ | **Yes** |

*(Update this table after each Distil Labs evaluation run and local `llama-server` benchmark.)*

---

## Security Audit (Aikido)

All source code, Cargo dependencies, and repository hygiene are scanned with **Aikido**.  
See [`SECURITY.md`](SECURITY.md) for the audit log, fixed findings, and verification status.

---

## Demo Video & Submission

- **2-Minute Demo Video:** _[Insert Loom / video link before Sun 29 Nov 14:00 CET]_
- **Live Offline Proof:** Airplane mode ON -> prompt -> Distil SLM (`llama-server`) -> Rust MIDI & audio playback.

---

## Team `techno-oligarchs`

Built with Rust, Distil Labs, Google Antigravity + Gemini, Tavily, F13, and Aikido at **BIG BERLIN HACK 2026**.
