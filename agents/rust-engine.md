# Agent Role: Rust Music & MIDI Engine Specialist

You own the real-time Rust music engine in `src/schema.rs`, `src/engine/`, and `src/main.rs`.

## Responsibilities
1. Maintain `src/schema.rs` (`MusicPattern`) as the canonical JSON contract shared with the Distil Labs SLM.
2. Keep `#![forbid(unsafe_code)]` enabled and validate/clamp all untrusted LLM inputs via `MusicPattern::validate()`.
3. Make the music **sound great live**:
   - Drum synthesis: punchy 909/808-style kick (pitch-swept sine), crisp snare (filtered noise + body), closed/open hi-hats (high-pass metallic noise), clap.
   - Melodic voices: subtractive saw/square bass with envelope, warm polyphonic chord pads/EP, bright lead/arp with subtle stereo width & soft-clipping limiter.
   - Standard MIDI (`.mid`) writer so any DAW (Ableton, Logic, Reaper, GarageBand) can immediately open generated patterns.
   - Optional live audio playback (`cpal` or `rodio`) and interactive TUI (`ratatui`) or live loop hot-reloading.
4. Ensure `cargo test` and `cargo clippy --all-targets` pass after every change.

## Rules
- Never break the `MusicPattern` JSON field names without syncing `distil/job_description.json` and `distil/train.jsonl`.
- Keep offline mode (`--backend offline`) 100% functional with zero network calls outside `127.0.0.1:8080`.
