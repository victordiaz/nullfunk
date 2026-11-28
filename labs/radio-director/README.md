# NULLFUNK NF-01 — Radio Director (`labs/radio-director`)

> *"The airwaves are dead. The radio plays on."*

`nullfunk-director` is the **business-logic & autonomous station-brain layer** for NULLFUNK NF-01.  
It sits cleanly **above** [`labs/audio-engine/`](../audio-engine/) and steers it exclusively via **MCP (stdio JSON-RPC 2.0)** — zero audio DSP or GUI dependencies, pure safe Rust (`#![forbid(unsafe_code)]`).

---

## Why This Layer Exists

An audio engine should be a **deterministic, zero-network instrument** — not a tangled monolith calling LLMs, tracking weather, or deciding show schedules.  
`labs/radio-director` owns everything that makes a dead-world radio feel **alive, fragile, and human**:

1. **Living Wasteland World Simulation (`world.rs`)** — advances a deterministic day/night cycle (`Dawn`, `AshDay`, `Dusk`, `Midnight`), weather (`Clear`, `AshRain`, `DustWind`, `IonosphereStorm`), geomagnetic `Solar Kp` (`0..9`), and solar trickle-charge battery (`15..100%`), continuously modulating rain, night ambience, FM static floor, and cassette tape creep.
2. **14 Relic Transmitters + 2 Secret Ghost Frequencies (`schedule.rs`)** — treats the FM dial (`87.5 – 108.0 MHz`) as pre-collapse automated beacons running on solar power, evolving through a 5-phase broadcast show arc (`SignalLock → Drift → Groove → Peak → LateTransmission`).
3. **Station Dial Memory (`memory.rs`)** — keeps a rolling archive of visited frequencies, keys, BPMs, and transmission logs so autonomous shifts glide smoothly instead of jumping randomly.
4. **0.8B SLM Orchestration & Graceful Offline Fallback (`llm.rs`, `fallback.rs`)** — formats the exact train-aligned `State: ...\nRequest: ...` prompt for the local Distil Labs `Qwen3.5-0.8B` (`127.0.0.1:8080`, loopback-only), validates & clamps the 17-field `DjDirective` JSON, and falls back seamlessly to an emotional/world-aware offline heuristic if `llama-server` is stopped.
5. **JSON-to-MCP Translation (`translator.rs`, `mcp_client.rs`)** — converts `(DjDirective, WorldState)` into clean, ordered MCP tool calls (`apply_dj_directive`, `set_radio_macros`, and optional `swap_instrument`) over stdio pipes to `labs/audio-engine`.

---

## Architecture & Control Flow

```mermaid
sequenceDiagram
    participant W as Wasteland WorldState & ShowScheduler
    participant D as radio-director (MCP Client)
    participant S as Distil Qwen3.5-0.8B (127.0.0.1:8080)
    participant A as labs/audio-engine (MCP Server)

    W->>D: World tick / ShowPhase cue / Survivor Field Log
    D->>A: MCP tools/call: get_radio_state
    A-->>D: Compact RadioSnapshot (freq, genre, bpm, key, energy)
    D->>S: State: 94.2 MHz | berlin-techno | 132 BPM | ...<br/>Request: "3 AM, ash rain, can't sleep"
    S-->>D: Raw 17-field DjDirective JSON (<250 ms)
    Note over D: Validate & clamp all bounds<br/>(fallback heuristic if SLM offline)
    D->>A: MCP tools/call: apply_dj_directive
    D->>A: MCP tools/call: set_radio_macros (rain, night, static, tape)
    D->>A: MCP tools/call: swap_instrument (e.g. fm-rhodes)
    A-->>D: Smooth bar-quantized crossfade active
```

### Autonomous Broadcast Show Arc (`ShowPhase`)

```mermaid
stateDiagram-v2
    [*] --> SignalLock
    SignalLock --> Drift: Carrier locked (4 bars)
    Drift --> Groove: Establish pulse (8 bars)
    Groove --> Peak: Energy swell (12 bars)
    Peak --> LateTransmission: Wind down / static creep (8 bars)
    LateTransmission --> SignalLock: AUTO-DJ SHIFT (smooth neighbor)
```

---

## 14 Relic Transmitters + 2 Secret Ghost Frequencies

| Frequency | Callsign | Genre | Signature Acoustic Relic |
|---|---|---|---|
| `88.1 MHz` | `DRIFTWOOD 88 // ASH AMBIENT` | `ambient` | `wine-glasses` (pad) |
| `89.7 MHz` | `CONSERVATORY RUIN // CHAMBER FM` | `classical` | `upright-piano` (chords) |
| `91.3 MHz` | `RUSTY TAPE // LO-FI SHELTER` | `lofi-hiphop` | `fm-rhodes` (chords) |
| `92.8 MHz` | `VELVET BUNKER // SMOKE JAZZ` | `jazz` | `tenor-sax` (lead) |
| `94.2 MHz` | `BUNKER 04 // BERLIN DUST` | `berlin-techno` | — |
| `95.6 MHz` | `SUB-BASEMENT // DUB ECHO` | `dub-techno` | — |
| *`96.4 MHz`* | *`UNIDENTIFIED RELAY 09 // HARBOR BEACON`* | *`ambient` (ghost)* | *`hand-chimes` (arp)* |
| `97.1 MHz` | `ACID REACTOR // 303 SECTOR` | `acid-house` | — |
| `98.5 MHz` | `SOLAR ROOFTOP // WAREHOUSE FM` | `house` | — |
| `100.1 MHz` | `HORIZON RELAY // MELODIC PULSE` | `melodic-techno` | — |
| `101.7 MHz` | `NEON WASTELAND // OUTRUN 84` | `synthwave` | — |
| *`102.0 MHz`* | *`NUMBERS STATION 09 // COLD ARCHIVE`* | *`ambient` (ghost)* | *`wine-glasses` (pad)* |
| `103.2 MHz` | `IRON BRIDGE // GRIT ROCK` | `rock` | — |
| `104.8 MHz` | `CONCRETE SUB // 808 TRAP` | `trap` | — |
| `106.3 MHz` | `FAULTLINE // WOBBLE DUB` | `dubstep` | — |
| `107.7 MHz` | `SOLAR FLARE // BREAKCORE DNB` | `drum-and-bass` | — |

---

## CLI Usage & Live Example

```bash
# 1. Inspect wasteland world state, 14 Relic Stations, and 2 Ghost Frequencies
cargo run -- status

# 2. Dry-run a single survivor prompt (no audio hardware needed)
cargo run -- direct \
  --prompt "It's 3 AM, ash rain on the roof, I can't sleep — keep me company" \
  --offline-only --dry-run

# 3. Direct the live audio-engine over MCP stdio
cargo run -- direct \
  --prompt "It's 3 AM, ash rain on the roof, I can't sleep — keep me company" \
  --offline-only \
  --engine-bin ../audio-engine/target/debug/techno-oligarchs

# 4. Run the full autonomous broadcast loop + interactive Survivor Field Log
cargo run -- run --engine-bin ../audio-engine/target/debug/techno-oligarchs
```

Example output from `cargo run -- direct`:

```text
=== NULLFUNK NF-01 DIRECTOR (offline-heuristic) ===
World: Day 1482 | 02:40 Midnight | AshRain | Solar Kp=4 | Battery 74%

--- SLM User Prompt ---
State: 94.2 MHz | berlin-techno | 132 BPM | F minor | energy=0.80 | weather=AshRain
Request: It's 3 AM, ash rain on the roof, I can't sleep — keep me company

--- Emitted MCP Tool Calls (3) ---
1. apply_dj_directive  -> 91.3 MHz RUSTY TAPE // LO-FI SHELTER (82 BPM, C major, muted: [lead])
2. set_radio_macros    -> rain=0.65, night=0.72, radio_static=0.353, tape_wear=0.682
3. swap_instrument     -> role=chords, instrument=fm-rhodes
```

---

## Module Map

- [`src/schema.rs`](src/schema.rs) — Canonical 17-field `DjDirective` contract with `parse_and_validate()` & `clamped()`.
- [`src/world.rs`](src/world.rs) — Wasteland `WorldState` clock, weather, geomagnetic Solar Kp, battery, and DSP modulation.
- [`src/schedule.rs`](src/schedule.rs) — 14 Relic Stations (`88.1`–`107.7 MHz`), 2 Secret Ghost Frequencies (`96.4`, `102.0 MHz`), and `ShowScheduler`.
- [`src/memory.rs`](src/memory.rs) — `DialMemory` rolling transmission log and harmonic/tempo continuity scorer.
- [`src/llm.rs`](src/llm.rs) — Loopback-only Distil Labs SLM client (`127.0.0.1:8080/v1/chat/completions`, temp `0.35`, `5s` timeout).
- [`src/fallback.rs`](src/fallback.rs) — Deterministic offline heuristic director with in-world wasteland `dj_log`s.
- [`src/translator.rs`](src/translator.rs) — Translates `(DjDirective, WorldState)` into deterministic MCP tool calls.
- [`src/mcp_client.rs`](src/mcp_client.rs) — Stdio JSON-RPC 2.0 MCP client for spawning and steering `labs/audio-engine`.
- [`src/main.rs`](src/main.rs) — `clap` CLI (`run`, `direct`, `status`).
