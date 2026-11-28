# AGENTS.md — Coding Agent Instructions

This repository is built by team **`techno-oligarchs`** for **BIG BERLIN HACK (Nov 28–29, 2026)**.  
Follow these rules across all coding agents (Google Antigravity, OpenCode, Claude Code, etc.).

---

## Core Mission

Build **NULLFUNK NF-01** (*"The airwaves are dead. The radio plays on."* — WALL-E meets Teenage Engineering): a **100% offline post-apocalyptic autonomous radio-synth in pure safe Rust** (`#![forbid(unsafe_code)]`), whose endless procedural audio engine and Radio DSP are steered in real time by a local **Distil Labs** fine-tuned Small Language Model (`Qwen3.5-0.8B` / `Qwen3.5-2B` via `llama-server`), enriched by **Tavily** (music theory research), **Gemini** (online teacher/hybrid mode), **F13** (hardware/UI visuals), and audited by **Aikido**.

---

## Non-Negotiable Architecture Rules

1. **Dual Single Source of Truth (`src/schema.rs`):**
   - **Primary Contract — `DjDirective`:** The exact JSON contract between the Distil Labs Autonomous DJ SLM (`distil/job_description.json`, `distil/dj_train.jsonl`, `distil/config.yaml`) and the Rust radio engine.
   - **Legacy/Clip Contract — `MusicPattern`:** Preserved for MIDI clip authoring, `.mid` export, DAW MCP tools, and `distil/train.jsonl` tests.
   - **Never change field names, enum variants, or numeric bounds in `src/schema.rs` without updating the matching `distil/` files in the same commit.**
   - **Never delete or break `distil/train.jsonl`** — legacy `MusicPattern` schema tests depend on it.
2. **Offline-First Core Path:**
   - Offline radio playback, procedural synthesis, FM dial tuning, and `llama-server` DJ steering (`http://127.0.0.1:8080/v1/chat/completions`) MUST work with zero internet access.
   - Never make online APIs (Tavily, Gemini, F13) a hard dependency of offline playback or MIDI/WAV export.
3. **Security Hygiene (Aikido Side Challenge):**
   - **NEVER** hardcode API keys, tokens, or credentials anywhere in code, tests, or docs.
   - Always load secrets from environment variables (`.env` is gitignored; document keys in `.env.example`).
   - Validate and clamp ALL LLM-generated numeric fields (`frequency_mhz`, `bpm`, `energy`, `mutation_rate`, `filter_cutoff`, `filter_resonance`, `radio_static`, `tape_wear`, `delay_mix`, `reverb_mix`, `transition_bars`, plus `MusicPattern` `pitch`, `velocity`, `step`, `duration_steps`, `bars`) before passing them to the synth, DSP, or MIDI writer so untrusted model output can never panic, blow up filters, or DoS the engine.
   - Enforce `#![forbid(unsafe_code)]`; avoid `unwrap()` on external/user/LLM inputs.
4. **Keep It Fast & Demo-Ready:**
   - Prefer lightweight, fast-compiling Rust crates over heavy frameworks.
   - Every PR / milestone must keep `cargo check` and `cargo test` green.

---

## Primary Canonical JSON Contract (`DjDirective`)

The Distil Labs Autonomous DJ SLM outputs **raw JSON only** (no markdown code fences, no commentary):

```json
{
  "station_name": "BUNKER 04 // BERLIN DUST",
  "dj_log": "Dust storm clearing over Sector 4. Locking 132 BPM hypnotic techno, opening filter sweep.",
  "genre": "berlin-techno",
  "frequency_mhz": 94.2,
  "bpm": 132,
  "key": "F minor",
  "energy": 0.78,
  "mutation_rate": 0.45,
  "filter_mode": "low_pass",
  "filter_cutoff": 4200.0,
  "filter_resonance": 0.35,
  "radio_static": 0.12,
  "tape_wear": 0.25,
  "delay_mix": 0.38,
  "reverb_mix": 0.30,
  "transition_bars": 4,
  "muted_roles": []
}
```

Exact bounds:
- `station_name`: non-empty string (`<= 64` chars)
- `dj_log`: non-empty string (`<= 200` chars)
- `genre`: `"berlin-techno" | "acid-house" | "melodic-techno" | "dub-techno" | "house" | "lofi-hiphop" | "dubstep" | "trap" | "drum-and-bass" | "synthwave" | "rock" | "jazz" | "classical" | "ambient"`
- `frequency_mhz`: float `87.5..=108.0`
- `bpm`: int `55..=180`
- `key`: string (e.g. `"F minor"`, `"C major"`, `"D minor"`, `"A minor"`, `"G minor"`, `"Eb major"`)
- `energy`, `mutation_rate`, `radio_static`, `tape_wear`, `delay_mix`, `reverb_mix`: float `0.0..=1.0`
- `filter_mode`: `"low_pass" | "high_pass" | "band_pass" | "notch"`
- `filter_cutoff`: float `80.0..=18000.0`
- `filter_resonance`: float `0.0..=0.85`
- `transition_bars`: int `1..=8`
- `muted_roles`: array of `"drums" | "bass" | "chords" | "pad" | "arp" | "lead" | "dub-stab"`

---

## Legacy / Clip JSON Contract (`MusicPattern`)

Preserved for clip-level MIDI export and DAW MCP tools (`distil/train.jsonl`):
- `channel`: `0..=15` (`9` = General MIDI percussion / drums).
- `instrument`: `"drums" | "bass" | "chords" | "lead" | "pad" | "arp"`.
- `step`: `0 .. (bars * steps_per_bar)`.
- `pitch`: `0..=127` (GM drums: `36`=kick, `38`=snare, `39`=clap, `42`=closed hat, `46`=open hat).
- `velocity`: `1..=127`, `duration_steps`: `1..=32`.

---

## Verification Commands

```bash
# Rust checks
cargo fmt --check
cargo clippy --all-targets
cargo test

# Quick smoke test (offline deterministic preset -> .mid + .wav)
cargo run -- demo --style berlin-techno --out output/smoke
```

---

## Role-Specific Agent Prompts

For parallel execution, load the relevant role prompt in `agents/`:
- `agents/rust-engine.md` — Endless procedural engine, Radio DSP, MIDI sequencer, audio playback, schema validation.
- `agents/distil-trainer.md` — Distil Labs CLI, `DjDirective` dataset generation, mutators, GGUF export.
- `agents/integrations-qa.md` — Tavily, Gemini, F13 clients, Aikido security audit, demo prep.
