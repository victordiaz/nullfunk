# NULLFUNK NF-01 — Radio Director (`labs/radio-director`)

> *"The airwaves are dead. The radio plays on."*

`nullfunk-director` is the **business-logic & autonomous station-brain layer** for NULLFUNK NF-01.  
It sits cleanly **above** [`labs/audio-engine/`](../audio-engine/) and steers it exclusively via **MCP (stdio JSON-RPC 2.0)** — zero audio DSP or GUI dependencies, pure safe Rust (`#![forbid(unsafe_code)]`).

---

## Why This Layer Exists

An audio engine should be a **deterministic, zero-network instrument** — not a tangled monolith calling LLMs, tracking weather, or deciding show schedules.  
`labs/radio-director` owns everything that makes a dead-world radio feel **alive, fragile, and human**:

1. **Living Wasteland World Simulation (`world.rs`)** — advances a deterministic day/night cycle (`Dawn`, `AshDay`, `Dusk`, `Midnight`), weather (`Clear`, `AshRain`, `DustWind`, `IonosphereStorm`), geomagnetic `Solar Kp` (`0..9`), and solar trickle-charge battery (`15..100%`), continuously modulating rain, night ambience, static floor, and cassette tape creep.
2. **28 Mood/Atmosphere Broadcast Channels (`schedule.rs`)** — frequency-free v2 channel ring spanning all 28 genres (`ambient`, `dark-ambient`, `drone`, `classical`, `neo-classical`, `lofi-hiphop`, `jazz`, `bossa-nova`, `soul-funk`, `reggae-dub`, `downtempo`, `afrobeat`, `berlin-techno`, `minimal-techno`, `dub-techno`, `acid-house`, `house`, `deep-house`, `melodic-techno`, `synthwave`, `vaporwave`, `shoegaze`, `post-rock`, `rock`, `trap`, `dubstep`, `drum-and-bass`, `liquid-dnb`), evolving through a 5-phase broadcast show arc (`SignalLock → Drift → Groove → Peak → LateTransmission`).
3. **Genre & Mood Continuity Memory (`memory.rs`)** — keeps a rolling archive of visited genres, keys, BPMs, and transmission logs so autonomous shifts glide smoothly between neighboring moods instead of jumping randomly.
4. **Offline SLM Orchestration & Graceful Fallback (`llm.rs`, `fallback.rs`)** — formats the exact v2 frequency-free `State: <genre> | <bpm> BPM | <key> | energy=<e> | weather=<w>\nRequest: <...>` prompt for local Distil Labs SLMs (`127.0.0.1:8080`, loopback-only), validates & clamps the 16-field `DjDirective` JSON, and falls back seamlessly to a synesthetic/world-aware offline heuristic if `llama-server` is stopped.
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
    D->>S: State: lofi-hiphop | 82 BPM | C major | energy=0.40 | weather=AshRain<br/>Request: "salty green"
    S-->>D: Raw 16-field DjDirective JSON (1.9 s Vulkan GPU)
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

## CLI Usage & Live Example (v2 · 28 Genres)

```bash
# 1. Inspect wasteland world state & all 28 mood/atmosphere channels
cargo run -- status

# 2. Dry-run a synesthetic prompt (no audio hardware needed)
cargo run -- direct --prompt "salty green" --offline-only --dry-run

# 3. Direct the live audio-engine over MCP stdio
cargo run -- direct \
  --prompt "salty green" \
  --engine-bin ../audio-engine/target/release/techno-oligarchs

# 4. Run the full autonomous broadcast loop + interactive Survivor Field Log
cargo run -- run --genre lofi-hiphop --engine-bin ../audio-engine/target/release/techno-oligarchs
```

Example output from `cargo run -- direct --prompt "salty green"`:

```text
=== NULLFUNK NF-01 DIRECTOR v2 (offline-heuristic) ===
World: Day 1482 | 02:40 Midnight | AshRain | Solar Kp=4 | Battery 74%

--- SLM User Prompt ---
State: lofi-hiphop | 82 BPM | C major | energy=0.40 | weather=AshRain
Request: salty green

--- Emitted MCP Tool Calls (3) ---
1. apply_dj_directive  -> reggae-dub · SALT HARBOR // KING DUB (92 BPM, D minor)
2. set_radio_macros    -> rain=0.65, night=0.72, radio_static=0.353, tape_wear=0.482
3. swap_instrument     -> role=arp, instrument=marimba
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
