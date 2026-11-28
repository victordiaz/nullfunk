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

---

## The Concept

You are the last survivor alive in a post-apocalyptic world. There is no internet, no satellites, and no broadcast towers left standing. The only thing you have is **NULLFUNK NF-01** (*WALL-E meets Teenage Engineering*) — a weathered, battery-powered hardware radio-synth that **locally generates entire radio stations *ad eternum***.

Turn the FM dial across **87.5 – 108.0 MHz** and the dead airwaves come alive:
- **14 Automated Relic Transmitters + 2 Secret Ghost Frequencies** (`96.4 MHz` Unidentified Harbor Relay & `102.0 MHz` Numbers Station 09), complete with inter-station FM static and analog heterodyne carrier whistles as you tune.
- **Endless, Organic, Never-Repeating Audio Engine (`labs/audio-engine`)** in pure safe Rust (`#![forbid(unsafe_code)]`) — real CC0 acoustic & vintage drum samples with Catmull-Rom interpolation, shared Markov chord progressions, sampled chord strumming, genre-pocket micro-timing & 8th/16th swing, ghost notes, hi-hat choke groups, legato 303 bass, master bus glue compression, Dattorro plate reverb, and phase-coherent cassette tape wear.
- **Autonomous Station Brain (`labs/radio-director`)** — a dedicated business-logic crate that simulates a living wasteland world (**Dawn / AshDay / Dusk / Midnight**, **Clear / AshRain / DustWind / IonosphereStorm**, geomagnetic **Solar Kp**, and solar battery trickle-charge), tracks broadcast show arcs and dial memory, and steers the audio engine cleanly over **MCP (stdio JSON-RPC 2.0)**.
- **Post-Trained 0.8B Offline DJ SLM (Distil Labs `Qwen3.5-0.8B`)** — runs 100% offline on laptop CPU in **<250 ms**. Rather than trying (and failing) to write raw MIDI notes, it acts as a **Radio Director & Show Producer**: translating emotional survivor field logs, weather anomalies, and `AUTO-DJ SHIFT` cues into a strict 17-field `DjDirective` JSON + an understated, haunting in-world radio transmission log.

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
    subgraph L3["Layer 3: Offline Distil Labs SLM (127.0.0.1:8080)"]
        SLM["Qwen3.5-0.8B GGUF (Q4_K_M, ~520 MB)<br/>~160 tokens · <250 ms CPU · Zero Internet"]
    end

    subgraph L2["Layer 2: labs/radio-director (Business Logic & MCP Client)"]
        WORLD["Wasteland WorldState<br/>Time · Weather · Solar Kp · Battery"]
        SCHED["ShowScheduler & DialMemory<br/>14 Relic Stations · 2 Ghost Freqs · 5-Phase Arc"]
        USER["Survivor Field Log<br/>Emotional Prompts & AUTO-DJ Shifts"]
        FALLBACK["Deterministic Offline Fallback<br/>(Graceful when llama-server is off)"]
        TRANS["JSON-to-MCP Translator<br/>(DjDirective + WorldState → MCP Calls)"]
        WORLD --> TRANS
        SCHED --> USER
        USER -->|"State + Request"| SLM
        SLM -->|"Raw 17-field DjDirective JSON"| TRANS
        USER -.->|"if offline"| FALLBACK
        FALLBACK -.-> TRANS
    end

    subgraph L1["Layer 1: labs/audio-engine (Pure Safe Rust MCP Server)"]
        MCP["MCP Server: nullfunk-audio-engine<br/>get_radio_state · apply_dj_directive<br/>set_radio_macros · swap_instrument<br/>set_musical_context · set_stem_mix · trigger_transition"]
        SEQ["Endless Procedural Sequencer<br/>Shared Markov Harmony · 8th/16th Swing<br/>Genre Pockets · Ghost Notes · Motif Evolution"]
        DSP["Organic Synth, Catmull-Rom Sampler & Radio DSP<br/>Legato 303 · Hi-Hat Choke · Sampled Strumming<br/>Phase-Coherent Tape Wear · Heterodyne Static<br/>Dattorro Plate · Bus Glue Comp · Mono Sub"]
        MCP --> SEQ --> DSP
    end

    TRANS ==>|"Stdio JSON-RPC 2.0 (MCP)"| MCP
    DSP --> OUT["Live Stereo Audio (cpal) · Virtual MIDI · .mid/.wav"]
```

### Organic Audio DSP & Humanization Signal Chain

```mermaid
flowchart LR
    SEQ["Shared-Harmony Sequencer<br/>(Genre Pocket + 8th/16th Swing + Ghost Notes)"] --> VOICES["64-Voice Poly Synth + Catmull-Rom Sampler<br/>(Free-Run Phase · Curved ADSR · Legato 303 · Choke)"]
    VOICES --> TRACK["Per-Track Chain<br/>(5ms Mute Ramp · Cytomic SVF · Chorus · Sidechain)"]
    TRACK --> SENDS["180 Hz HPF Sends<br/>(Tape Dub Delay + 18ms Pre-Delay Dattorro Plate)"]
    TRACK --> BUS["Master Bus<br/>(Macro SVF · Phase-Coherent Tape Wear · Heterodyne Static)"]
    SENDS --> BUS
    BUS --> GLUE["Master Polish<br/>(120 Hz Side-HPF Mono Sub · 2.5:1 Bus Glue Comp · Soft Limiter)"]
```

---

## Why Post-Train `Qwen3.5-0.8B` with Distil Labs?

| Dimension | Raw LLM MIDI (`MusicPattern`) | Base 0.8B Prompted | **Distil Labs `Qwen3.5-0.8B` (`DjDirective`)** |
|---|---|---|---|
| **Output Budget** | ~800–1,500 tokens / 4 bars | Unreliable length, prose chatter | **~160 tokens** strict raw JSON |
| **Offline CPU Latency** | 4–12 seconds (dead air) | Unpredictable | **<250 ms** on laptop CPU |
| **Schema & Bounds** | Truncates, off-key notes | Invents invalid enums / fences | **Near-100%** strict 17-field validity |
| **Musicality** | Hallucinates clashes | Generic mid-range knobs | Correlated genre ↔ BPM ↔ modal scale ↔ DSP |
| **In-World Voice** | None | Narrates BPM & filter Hz | Haunting, human shortwave operator (`dj_log`) |
| **Playback Duration** | Loops 4 bars | Static | **Infinite, never-repeating** evolution |

---

## Frequency Band Station Map (`87.5 – 108.0 MHz`)

| Frequency | Station Callsign | Genre Slug | Typical BPM | Character |
|---|---|---|---|---|
| **88.1 MHz** | `DRIFTWOOD 88 // ASH AMBIENT` | `ambient` | 62–82 | Sustained drones, wine-glasses, cavernous reverb |
| **89.7 MHz** | `CONSERVATORY RUIN // CHAMBER FM` | `classical` | 68–108 | Strumming upright piano & strings on decaying tape |
| **91.3 MHz** | `RUSTY TAPE // LO-FI SHELTER` | `lofi-hiphop` | 72–88 | Dusty FM Rhodes 7ths, laid-back swung boom-bap |
| **92.8 MHz** | `VELVET BUNKER // SMOKE JAZZ` | `jazz` | 88–124 | 8th-swung ride, walking bass, warm tenor sax |
| **94.2 MHz** | `BUNKER 04 // BERLIN DUST` | `berlin-techno` | 128–142 | Driving 4/4 rumble, hypnotic 16th bass, resonant sweeps |
| **95.6 MHz** | `SUB-BASEMENT // DUB ECHO` | `dub-techno` | 114–124 | Deep sub pulse, tape-saturated dub delay stabs |
| *96.4 MHz* | *`UNIDENTIFIED RELAY 09 // HARBOR BEACON`* | *(ghost)* | *66* | *Secret weak-carrier chimes & foghorn drone* |
| **97.1 MHz** | `ACID REACTOR // 303 SECTOR` | `acid-house` | 122–132 | Legato-gliding 303 acid lines, 909 hats & claps |
| **98.5 MHz** | `SOLAR ROOFTOP // WAREHOUSE FM` | `house` | 118–128 | Uplifting four-on-the-floor groove, crisp open hats |
| **100.1 MHz** | `HORIZON RELAY // MELODIC PULSE` | `melodic-techno` | 120–128 | Rolling minor basslines, emotive arps, cinematic pads |
| **101.7 MHz** | `NEON WASTELAND // OUTRUN 84` | `synthwave` | 100–118 | Gated snare on 2 & 4, octave bass, retro arpeggios |
| *102.0 MHz* | *`NUMBERS STATION 09 // COLD ARCHIVE`* | *(ghost)* | *70* | *Secret shortwave pulse & wine-glass static* |
| **103.2 MHz** | `IRON BRIDGE // GRIT ROCK` | `rock` | 108–138 | Driving backbeat, crunchy chords, high-energy bass |
| **104.8 MHz** | `CONCRETE SUB // 808 TRAP` | `trap` | 132–150 | Half-time 808 snare, booming sub slides, rapid hats |
| **106.3 MHz** | `FAULTLINE // WOBBLE DUB` | `dubstep` | 138–144 | Half-time stomp, notched midrange, cavernous sub |
| **107.7 MHz** | `SOLAR FLARE // BREAKCORE DNB` | `drum-and-bass` | 168–178 | Frantic two-step breakbeats, rolling reese bass |

---

## Repository Structure

```text
techno-oligarchs/
├── README.md                        # Concept, renders, diagrams & quick start
├── ARCHITECTURE.md                  # System architecture & security guarantees
├── AGENTS.md                        # Coding-agent rules & canonical JSON contracts
├── SECURITY.md                      # Aikido security audit checklist
├── assets/                          # Logos, hardware renders & F13 UI mockups
├── distil/                          # Distil Labs "Going Offline" training workspace
│   ├── use-case.md                  # Autonomous DJ task spec & hardware targets
│   ├── config.yaml                  # Qwen3.5-0.8B LoRA training & synthgen config
│   ├── job_description.json         # Canonical system prompt & LLM-as-a-judge rubric
│   ├── dj_train.jsonl               # 22 validated in-world DjDirective seed examples
│   ├── generate_teacher_samples.py  # Teacher dataset generator (Gemini / OpenAI / Offline)
│   └── train.jsonl                  # Legacy MusicPattern seeds (preserved for tests)
└── labs/
    ├── audio-engine/                # Layer 1: Pure safe Rust audio engine & MCP server
    │   ├── Cargo.toml
    │   ├── samples/                 # 38 CC0 acoustic & vintage drum WAVs
    │   └── src/                     # engine/{live,generator,sampler,synth}, mcp/, schema.rs, ui/
    ├── radio-director/              # Layer 2: Autonomous Station Brain & MCP client
    │   ├── Cargo.toml
    │   ├── README.md
    │   └── src/                     # world.rs, schedule.rs, memory.rs, llm.rs, fallback.rs, translator.rs, mcp_client.rs
    ├── visuals/                     # WebGL / Three.js tactical HUD & hardware controller
    └── 3d-model/                    # Blender hardware scene & studio renders
```

---

## Quick Start

### 1. Build & Test Both Rust Crates

```bash
# Layer 1: Audio Engine + MCP Server (36 tests)
cd labs/audio-engine
cargo build --release
cargo test

# Layer 2: Radio Director + MCP Client (13 tests)
cd ../radio-director
cargo build --release
cargo test
```

### 2. Add the Fine-Tuned Offline Model (`distil/nullfunk-dj.gguf`)

The fine-tuned Distil Labs **`Qwen3.5-0.8B` (`Q8_0`, 775 MB)** GGUF weights are **gitignored** (`*.gguf` in `.gitignore`) so the repository stays lightweight.  
To enable 100% offline AI DJ steering, place the model file manually at:

```text
distil/nullfunk-dj.gguf
```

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

## Live Offline Benchmark (`nullfunk-dj-v1-0.8b.gguf`)

Measured 100% offline (zero internet) across 15 diverse prompts (5 synesthetic 2–3 word vibes, 5 emotional survivor logs, 2 tactical single-station edits, 2 `AUTO-DJ SHIFT`s, 1 modal request) on a laptop with **Intel i7-10710U + NVIDIA GTX 1650 Max-Q (4 GB VRAM)**:

| Configuration | File Size | Valid JSON / 17-Field / No-Jargon / Band-Map | Speed | p50 Latency |
|---|---|---|---|---|
| `Q8_0` on CPU (`i7-10710U`) | 775 MB | **15/15 · 15/15 · 15/15 · 15/15 (100%)** | `26.2 tok/s` | `6.83 s` |
| `Q4_K_M` on CPU (`i7-10710U`) | 510 MB | **15/15 · 15/15 · 15/15 · 15/15 (100%)** | `28.1 tok/s` | `6.40 s` |
| **`Q8_0` on GTX 1650 (Vulkan)** | **775 MB** | **15/15 · 15/15 · 15/15 · 15/15 (100%)** | **`74.8 tok/s`** | **`2.37 s`** |
| **`Q4_K_M` on GTX 1650 (Vulkan)** | **510 MB** | **15/15 · 15/15 · 15/15 · 15/15 (100%)** | **`93.2 tok/s`** | **`1.94 s`** |

### Real Sample Outputs from the Local 0.8B Model

| Input Request | Output Station & Musical State | In-World `dj_log` |
|---|---|---|
| `"salty green"` | `94.2 MHz` `NF-01 // VERDIGRIS RELAY` · `berlin-techno` · `130 BPM` · `F# minor` | *"Ash rain tastes like sea salt tonight. Tuned the dial down to the green veins on the roof—keep your boots dry out there."* |
| `"It's 3 AM, ash rain on the roof, I can't sleep"` | `88.1 MHz` `ambient` · `62 BPM` · `Ab major` | *"Still awake up here on the roof. Ash is tapping soft on the tin, and the battery bank is holding steady. Pull your blanket close—I'll keep the dial warm till first light."* |
| `"Solar flare just lit up the sky, sprinting back to the hatch!"` | `107.7 MHz` `drum-and-bass` · `172 BPM` · `F minor` | *"Sky's burning green over the ridge. Keep your head down and your boots moving—I'll hold the signal steady till you lock that hatch."* |
| `"Stay on this station, drop the drums and leave just the haze"` | `95.6 MHz` `dub-techno` · `118 BPM` · `F minor` *(preserved station!)* | *"Ash rain tapping on the skylight. Pulling the floor out so we can just let the echoes hang in the dark a while."* |
| `"Give me dark E phrygian 303 acid from the reactor basement"` | `97.1 MHz` `acid-house` · `128 BPM` · `E phrygian` | *"Clear sky over the cooling towers, but the concrete below hums. Pulling the dial down to the basement floor for you—something dark to keep the chill out."* |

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

Built with Rust, Distil Labs, Google Antigravity + Gemini, Tavily, F13, and Aikido at **BIG BERLIN HACK 2026**.
