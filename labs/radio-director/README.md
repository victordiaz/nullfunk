# NULLFUNK NF-01 — Radio Director (`labs/radio-director`)

The **business-logic & autonomous station-brain layer** for NULLFUNK NF-01.
`nullfunk-director` sits cleanly **above** `labs/audio-engine/` and steers it exclusively via **MCP (stdio JSON-RPC 2.0)** — zero audio DSP or GUI dependencies, pure safe Rust (`#![forbid(unsafe_code)]`).

## 3-Layer Architecture

```text
+-----------------------------------------------------------------------+
| Layer 3: Distil Labs Autonomous DJ SLM (100% Offline, Loopback HTTP)  |
|   Qwen3.5-0.8B / 2B served by llama-server on 127.0.0.1:8080          |
|   Input:  State: <freq> MHz | <genre> | <bpm> BPM | <key> | ...       |
|           Request: <survivor log or AUTO-DJ SHIFT cue>                |
|   Output: Strict 17-field raw JSON DjDirective                        |
+-----------------------------------------------------------------------+
                                  ^  |
                    HTTP (5s)     |  |  DjDirective JSON
                    (or offline   |  |  (validated & clamped)
                     fallback)    |  v
+-----------------------------------------------------------------------+
| Layer 2: nullfunk-radio-director (THIS CRATE)                         |
|   - WorldState: Dawn/AshDay/Dusk/Midnight, weather, Solar Kp, battery |
|   - ShowScheduler: 14 Relic Stations + 2 Ghost Freqs, 5-phase show arc|
|   - DialMemory: Rolling transmission log, harmonic/tempo continuity   |
|   - Translator: (DjDirective, WorldState) -> deterministic MCP calls  |
+-----------------------------------------------------------------------+
                                  |
                  MCP stdio JSON-RPC 2.0 (pipes)
                  apply_dj_directive / set_radio_macros / swap_instrument
                                  v
+-----------------------------------------------------------------------+
| Layer 1: labs/audio-engine (`nullfunk mcp`)                           |
|   Endless procedural synth, Euclidean polyrhythms, Radio DSP, CPAL    |
+-----------------------------------------------------------------------+
```

## CLI Usage

```bash
# Inspect wasteland world state, 14 Relic Stations, and 2 Ghost Frequencies
cargo run -- status

# Dry-run a single survivor prompt (prints SLM prompt, validated DjDirective, and MCP calls)
cargo run -- direct --prompt "ash rain on the bunker roof, can't sleep" --offline-only --dry-run

# Direct with local Distil Labs SLM (falls back gracefully if llama-server is stopped)
cargo run -- direct --prompt "drop the drums for a tense breakdown" --dry-run

# Launch the full autonomous broadcast loop driving audio-engine over MCP stdio
cargo run -- run --engine-bin ../audio-engine/target/debug/techno-oligarchs
```

## Module Map

- `src/schema.rs` — Canonical 17-field `DjDirective` contract with `parse_and_validate()` & `clamped()`.
- `src/world.rs` — Wasteland `WorldState` clock, weather, geomagnetic Solar Kp, battery, and DSP modulation.
- `src/schedule.rs` — 14 Relic Stations (`88.1`–`107.7 MHz`), 2 Secret Ghost Frequencies (`96.4`, `102.0 MHz`), and `ShowScheduler`.
- `src/memory.rs` — `DialMemory` rolling transmission log and continuity scorer.
- `src/llm.rs` — Loopback-only Distil Labs SLM client (`127.0.0.1:8080/v1/chat/completions`, temp `0.35`, `5s` timeout).
- `src/fallback.rs` — Deterministic offline heuristic director with in-world wasteland `dj_log`s.
- `src/translator.rs` — Translates `(DjDirective, WorldState)` into deterministic MCP tool calls.
- `src/mcp_client.rs` — Stdio JSON-RPC 2.0 MCP client for spawning and steering `labs/audio-engine`.
- `src/main.rs` — `clap` CLI (`run`, `direct`, `status`).
