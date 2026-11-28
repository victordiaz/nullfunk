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
> **Main Track:** Distil Labs — *Going Offline*  
> **Side Challenges:** Best use of Gemini (Google DeepMind) · Best use of Tavily · Most Secure Build (Aikido) · Visuals with F13

**NULLFUNK NF-01** (*WALL-E meets Teenage Engineering*) is a **100% offline post-apocalyptic autonomous radio-synth** written in pure safe **Rust** (`#![forbid(unsafe_code)]`).  
Its procedural audio engine generates **endless, never-repeating music forever** across 14 wasteland FM stations (`87.5 – 108.0 MHz`) with authentic post-apocalyptic radio DSP (FM static, RF crackle, tape wear, resonant multi-mode filter, dub delay, and reverb)—steered in real time by a local **Distil Labs** fine-tuned Small Language Model (`Qwen3.5-0.8B` / `Qwen3.5-2B`) acting as an **Autonomous Radio Station DJ** in **<300 ms on laptop CPU**.

See [`ARCHITECTURE.md`](ARCHITECTURE.md) for the full system design, frequency band station map, and DSP architecture.

---

## Industrial Design & Concept Renders

<p align="center">
  <img src="assets/concept-render-hero.png" alt="NULLFUNK NF-01 Hero Hardware Render" width="760" />
</p>

<p align="center">
  <img src="assets/concept-render-world.png" alt="NULLFUNK NF-01 Wasteland Environment Render" width="760" />
</p>

<p align="center">
  <img src="assets/concept-hardware-schematic.svg" alt="NULLFUNK NF-01 Hardware Schematic" width="760" />
</p>

---

## Radio Faceplate & DJ Console UI (F13)

<p align="center">
  <img src="assets/ui-radio-faceplate.svg" alt="NULLFUNK NF-01 Radio Faceplate UI" width="760" />
</p>

<p align="center">
  <img src="assets/ui-dj-console.svg" alt="NULLFUNK NF-01 Autonomous DJ Console UI" width="760" />
</p>

---

## Architecture at a Glance

```text
  Listener Mood / Scene Prompt  ──┐
  AUTO-DJ Shift Timer           ──┼─► Local Distil Labs DJ SLM (llama-server, 127.0.0.1:8080)
  FM Dial Tune (87.5–108.0 MHz) ──┘     Qwen3.5-0.8B / 2B GGUF · ~150 tokens · <300 ms CPU
                                                │
                                                ▼ Strict JSON DjDirective (17 clamped fields)
                                      ┌───────────────────────────────────────────────┐
                                      │   Endless Procedural Rust Audio Engine        │
                                      │   • 14 Genre Profiles (Never Repeats)         │
                                      │   • Smooth Bar-Quantized Crossfades (1–8b)    │
                                      │   • Multi-Mode Filter (LP/HP/BP/Notch + Reso) │
                                      │   • Radio DSP (Static, Crackle, Tape Wear)    │
                                      │   • Dub Delay + Reverb + 7-Role Poly Synth    │
                                      └───────────────────────┬───────────────────────┘
                                                              ▼
                                        Live Stereo Audio · Virtual MIDI · .mid/.wav
```

---

## Partner Technologies Used (5 Partners)

| Partner | Role in NULLFUNK NF-01 | Track / Side Challenge |
|---|---|---|
| **Distil Labs** | Synthetic data generation, LLM-as-a-judge validation, and fine-tuning a compact `Qwen3.5-0.8B` / `Qwen3.5-2B` SLM to act as an offline Autonomous Radio DJ emitting strict `DjDirective` JSON in <300 ms. | **Main Track:** *Going Offline* |
| **Google DeepMind (Gemini & Antigravity)** | Core engineering with Google Antigravity + Gemini; live Gemini integration for online teacher benchmarking and hybrid DJ steering mode. | **Side Challenge:** *Best use of Gemini* |
| **Tavily** | Real-time search & extraction of genre theory, BPM ranges, scales, and production signatures to enrich style briefs and ground DJ directives. | **Side Challenge:** *Best use of Tavily* |
| **F13** | Precision visual generation for NULLFUNK NF-01 hardware concepts, faceplate/console UI mockups, and dynamic station artwork. | **Partner Tech** |
| **Aikido** | Automated SAST, Cargo/Python dependency vulnerability scanning, and secret detection across the repository prior to submission. | **Side Challenge:** *Most Secure Build* |

---

## Key Features

- **100% Offline Autonomous Radio DJ:** Runs a Distil Labs fine-tuned SLM (`Qwen3.5-0.8B` ~520 MB or `Qwen3.5-2B` ~1.2 GB `Q4_K_M`) locally via `llama-server` with zero internet access required.
- **Endless Procedural Rust Engine:** Never repeats a static 4-bar loop; continuously mutates drums, bass, chords, pads, arps, leads, and dub stabs in-key with smooth bar-quantized transitions.
- **Post-Apocalyptic Radio DSP:** Dial in FM static, RF crackle, cassette tape wear (wow/flutter & saturation), multi-mode resonant filters (`low_pass`, `high_pass`, `band_pass`, `notch`), dub delay, and reverb.
- **14 Wasteland Stations (`87.5 – 108.0 MHz`):** From `88.1 MHz` (*DRIFTWOOD 88 // ASH AMBIENT*) and `94.2 MHz` (*BUNKER 04 // BERLIN DUST*) to `107.7 MHz` (*SOLAR FLARE // BREAKCORE DNB*).
- **Dual Strict Contracts (`src/schema.rs`):** Primary `DjDirective` contract for live radio steering + preserved `MusicPattern` contract for MIDI clip authoring, `.mid`/`.wav` export, and 17 MCP DAW tools.
- **Security-Audited (Aikido):** `#![forbid(unsafe_code)]`, strict clamping of all untrusted LLM fields, zero hardcoded credentials, documented in [`SECURITY.md`](SECURITY.md).

---

## Repository Structure

```text
techno-oligarchs/
├── README.md                 # Project showcase, visuals & quick start
├── ARCHITECTURE.md           # Full NULLFUNK NF-01 architecture & FM station table
├── PLAN.md                   # Weekend execution plan & task split (Sat–Sun 14:00 CET)
├── AGENTS.md                 # Coding-agent rules & dual JSON contracts
├── SECURITY.md               # Aikido security audit checklist & findings log
├── Cargo.toml                # Rust crate manifest
├── .env.example              # Environment variable template (optional online keys)
├── assets/                   # NULLFUNK NF-01 logo, hardware renders & F13 UI mockups
│   ├── nullfunk-logo.svg
│   ├── concept-render-hero.png
│   ├── concept-render-world.png
│   ├── concept-hardware-schematic.svg
│   ├── ui-radio-faceplate.svg
│   └── ui-dj-console.svg
├── distil/                   # Distil Labs "Going Offline" training workspace
│   ├── use-case.md           # NULLFUNK NF-01 Autonomous DJ task spec & hardware targets
│   ├── config.yaml           # Hackathon training config (Qwen3.5-0.8B / 2B, mutators)
│   ├── job_description.json  # System prompt, synthgen & LLM-as-a-judge rubric
│   ├── dj_train.jsonl        # 15 validated DjDirective seed examples
│   └── train.jsonl           # Legacy MusicPattern seed examples (preserved for tests)
└── src/                      # Pure safe Rust audio engine, DJ clients & MCP server
    ├── main.rs               # CLI entrypoint (radio, live, mcp, demo, generate)
    ├── schema.rs             # Canonical DjDirective + MusicPattern contracts
    ├── engine/               # Procedural sequencer, poly synth, radio DSP, MIDI/WAV
    ├── llm/                  # Offline llama-server & online Gemini clients
    ├── mcp/                  # Stdio JSON-RPC 2.0 MCP server (17 tools)
    ├── ui/                   # Terminal / web faceplate UI
    └── integrations/         # Tavily style research & F13 visuals clients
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
# Optional online keys: TAVILY_API_KEY, GEMINI_API_KEY, F13_API_KEY.
# 100% offline radio mode via llama-server needs NO API keys.
```

### 3. Build & Test the Rust Engine

```bash
cargo build --release
cargo test
```

### 4. Start the Offline Distil Labs DJ Server (`llama-server`)

```bash
llama-server -m distil/nullfunk-dj.gguf --jinja --port 8080 \
  --chat-template-kwargs '{"enable_thinking": false}'
```

### 5. Launch NULLFUNK NF-01 (Live Radio / MCP / Demo)

```bash
# Jam live with built-in endless radio / presets:
cargo run -- live --style berlin-techno --virtual-midi

# Start the live stereo audio engine + virtual MIDI port via MCP (17 tools):
cargo run -- mcp --virtual-midi

# Quick deterministic offline smoke test -> .mid + .wav:
cargo run -- demo --style berlin-techno --out output/berlin_techno

# Generate with the offline Distil Labs SLM (Airplane Mode OK):
cargo run -- generate \
  --prompt "It's raining ash outside, give me warm dusty lo-fi with heavy tape wear" \
  --backend offline \
  --out output/live_offline
```

### 6. Optional Online Modes (Tavily / Gemini / F13)

```bash
# Research genre theory via Tavily
cargo run -- research-style "Berlin Dub Techno"

# Compare against Gemini online teacher / hybrid mode
cargo run -- generate \
  --prompt "Solar flare hit the antenna — crank static and launch frantic 172 BPM drum & bass" \
  --backend gemini \
  --out output/gemini_dnb

# Generate matching station visuals via F13
cargo run -- cover-art \
  --prompt "Weathered post-apocalyptic portable FM synth radio in a concrete bunker" \
  --out output/station_cover.png
```

---

## Distil Labs Model & Benchmarks

See [`distil/use-case.md`](distil/use-case.md), [`distil/config.yaml`](distil/config.yaml), and [`distil/dj_train.jsonl`](distil/dj_train.jsonl) for the full training configuration.

| Model | Size (Quant) | Valid `DjDirective` % | DJ Judge Score | Latency (Laptop CPU) | Offline? |
|---|---|---|---|---|---|
| Teacher (`zai.glm-5.3-low-thinking`) | Cloud | _TBD_ | _TBD_ | _TBD_ | No |
| Gemini Baseline | Cloud | _TBD_ | _TBD_ | _TBD_ | No |
| **Distil DJ SLM (`Qwen3.5-0.8B`)** | ~520 MB (`Q4_K_M`) | _TBD_ | _TBD_ | _TBD_ (<200 ms target) | **Yes** |
| **Distil DJ SLM (`Qwen3.5-2B`)** | ~1.2 GB (`Q4_K_M`) | _TBD_ | _TBD_ | _TBD_ (<300 ms target) | **Yes** |

*(Update this table after each Distil Labs evaluation run and local `llama-server` benchmark.)*

---

## Security Audit (Aikido)

All source code, Cargo dependencies, and repository hygiene are scanned with **Aikido**.  
See [`SECURITY.md`](SECURITY.md) for the audit log, fixed findings, and verification status.

---

## Demo Video & Submission

- **2-Minute Demo Video:** _[Insert Loom / video link before Sun 29 Nov 14:00 CET]_
- **Live Offline Proof:** Airplane mode ON → turn FM dial / send mood prompt → Distil Labs DJ SLM (`llama-server`, <300 ms) → endless Rust procedural synth + Radio DSP plays live.

---

## Team `techno-oligarchs`

Built with Rust, Distil Labs, Google Antigravity + Gemini, Tavily, F13, and Aikido at **BIG BERLIN HACK 2026**.
