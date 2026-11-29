# NULLFUNK NF-01 — Video Demo Script & Qwen SLM Input/Output Pairs

*"The airwaves are dead. The radio plays on."*

A survivor doesn't ask a salvaged post-apocalyptic radio for *"126 BPM acid house in A minor"* — they type a feeling, a weather memory, or a fragment of the room around them. The offline post-trained **Qwen SLM** translates that human fragment into a validated `DjDirective` JSON payload that steers the pure-Rust procedural radio-synth in real time.

Each preset below is embedded directly as a 1-click **DEMO PRESETS** button in the native GUI (`crates/audio-engine/src/ui/mod.rs`) and stored as both individual `.json` files and combined `demo_pairs.jsonl`.

| # | GUI Button | Human Input (what the listener types) | Resulting Sound / Mode | JSON File |
|---|---|---|---|---|
| 01 | `01 CLASSICAL` | `"rain on the cracked conservatory glass"` | Chamber Classical (`D harmonic minor`, drums muted) | [01_chamber_classical.json](01_chamber_classical.json) |
| 02 | `02 ACID 303` | `"copper wire sparking in the bunker"` | Punchy 126 BPM 303 Acid House (`A minor`) | [02_acid_reactor_303.json](02_acid_reactor_303.json) |
| 03 | `03 AMBIENT` | `"3 AM ash snow, I can't sleep"` | Japanese `D hirajoshi` Ambient + Just Intonation shimmer | [03_ash_ambient_koto.json](03_ash_ambient_koto.json) |
| 04 | `04 JAZZ` | `"last candle in the empty lounge"` | Swung 116 BPM Smoke Jazz (`D dorian`, blues bends) | [04_smoke_jazz_club.json](04_smoke_jazz_club.json) |
| 05 | `05 DRONE` | `"just the reactor hum keeping the frost back"` | Deep subterranean `C in-sen` Drone (58 BPM) | [05_monolith_drone.json](05_monolith_drone.json) |
| 06 | `06 MAQAM` | `"orange dust drifting across the dry basin"` | Microtonal 92 BPM Downtempo (`D maqam bayati`, -50c) | [06_eastern_maqam_downtempo.json](06_eastern_maqam_downtempo.json) |
| 07 | `07 FUNK` | `"found a warm tape under the floorboards"` | Groovy 108 BPM Soul Funk (`E dorian`) | [07_chrome_soul_funk.json](07_chrome_soul_funk.json) |
| 08 | `08 DUB` | `"heavy fog over the flooded subway"` | Deep 76 BPM One-Drop Reggae Dub (`G minor`) | [08_kingston_reggae_dub.json](08_kingston_reggae_dub.json) |

---

## Combined Pairs (`demo_pairs.jsonl`)
See [demo_pairs.jsonl](demo_pairs.jsonl) for the exact `{"input": "...", "output": "{...}"}` training/inference format matching `distil/dj_train.jsonl`.
