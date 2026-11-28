# AGENTS.md — Coding Agent Instructions

This repository is built by team **`techno-oligarchs`** for **BIG BERLIN HACK (Nov 28–29, 2026)**.  
Follow these rules across all coding agents (Google Antigravity, OpenCode, Claude Code, etc.).

---

## Core Mission

Build an **offline-first, real-time AI MIDI composition & synthesis engine in Rust**, powered by a **Distil Labs** fine-tuned Small Language Model (SLM) running locally via `llama-server`, enriched by **Tavily** (music theory research), **Gemini** (online baseline/hybrid mode), **F13** (precision cover art), and audited by **Aikido**.

---

## Non-Negotiable Architecture Rules

1. **Single Source of Truth (`src/schema.rs`):**
   - The `MusicPattern` JSON schema in `src/schema.rs` is the exact contract between the Distil Labs SLM (`distil/job_description.json`, `distil/train.jsonl`) and the Rust engine.
   - **Never change field names or types in `src/schema.rs` without updating `distil/job_description.json` and `distil/train.jsonl` in the same commit.**
2. **Offline-First Core Path:**
   - `generate --backend offline` MUST work with zero internet access (`http://127.0.0.1:8080/v1/chat/completions`).
   - Never make online APIs (Tavily, Gemini, F13) a hard dependency of offline playback or MIDI export.
3. **Security Hygiene (Aikido Side Challenge):**
   - **NEVER** hardcode API keys, tokens, or credentials anywhere in code, tests, or docs.
   - Always load secrets from environment variables (`.env` is gitignored; document keys in `.env.example`).
   - Validate and clamp all LLM-generated numeric fields (`bpm`, MIDI `pitch` 0..=127, `velocity` 1..=127, `step`, `duration_steps`, `bars`) before passing them to the synth or MIDI writer so untrusted model output can never panic or DoS the engine.
   - Avoid `unsafe` Rust unless strictly required and documented; avoid `unwrap()` on external/user/LLM inputs.
4. **Keep It Fast & Demo-Ready:**
   - Prefer lightweight, fast-compiling Rust crates over heavy frameworks.
   - Every PR / milestone must keep `cargo check` and `cargo test` green.

---

## Canonical JSON Contract (`MusicPattern`)

The Distil Labs SLM outputs **raw JSON only** (no markdown code fences, no commentary):

```json
{
  "title": "Tresor Basement 3AM",
  "style": "berlin-techno",
  "bpm": 134,
  "key": "F minor",
  "bars": 4,
  "steps_per_bar": 16,
  "tracks": [
    {
      "name": "drums",
      "instrument": "drums",
      "channel": 9,
      "notes": [
        { "step": 0, "pitch": 36, "velocity": 120, "duration_steps": 1 }
      ]
    }
  ]
}
```

- `channel`: `0..=15` (`9` = General MIDI percussion / drums).
- `instrument`: one of `"drums"`, `"bass"`, `"chords"`, `"lead"`, `"pad"`, `"arp"`.
- `step`: `0 .. (bars * steps_per_bar)`.
- `pitch`: `0..=127` (MIDI note number; for drums: `36`=kick, `38`=snare, `42`=closed hat, `46`=open hat, `39`=clap).
- `velocity`: `1..=127`.
- `duration_steps`: `1..=32`.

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
- `agents/rust-engine.md` — Synth, MIDI sequencer, audio playback, schema validation.
- `agents/distil-trainer.md` — Distil Labs CLI, dataset generation, mutators, GGUF export.
- `agents/integrations-qa.md` — Tavily, Gemini, F13 clients, Aikido security audit, demo prep.
