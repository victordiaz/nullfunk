# NULLFUNK NF-01 — Video Demo Script & Qwen SLM Input/Output Pairs

*"The airwaves are dead. The radio plays on."*

A survivor doesn't ask a salvaged post-apocalyptic radio for *"126 BPM acid house in A minor"* — they type a feeling, a weather memory, or a fragment of the room around them. The offline post-trained **Qwen SLM** translates that human fragment into a validated `DjDirective` JSON payload that steers the pure-Rust procedural radio-synth in real time.

Each preset below is embedded directly as a 1-click **DEMO PRESETS** button in the native GUI (`crates/audio-engine/src/ui/mod.rs`) and stored as both individual `.json` files and combined `demo_pairs.jsonl`.

| # | GUI Button | Human Input (what the listener types) | Resulting Sound / Mode | JSON File |
|---|---|---|---|---|
| 01 | `01 ACID 303` | `"copper wire sparking in the bunker"` | Punchy 126 BPM 303 Acid House (`A minor`) | [01_acid_reactor_303.json](01_acid_reactor_303.json) |
| 02 | `02 FUNK` | `"found a warm tape under the floorboards"` | Groovy 108 BPM Soul Funk (`E dorian`) | [02_chrome_soul_funk.json](02_chrome_soul_funk.json) |
| 03 | `03 DUB` | `"heavy fog over the flooded subway"` | Deep 76 BPM One-Drop Reggae Dub (`G minor`) | [03_kingston_reggae_dub.json](03_kingston_reggae_dub.json) |
| 04 | `04 MAQAM` | `"orange dust drifting across the dry basin"` | Microtonal 92 BPM Downtempo (`D maqam bayati`, -50c) | [04_eastern_maqam_downtempo.json](04_eastern_maqam_downtempo.json) |
| 05 | `05 JAZZ` | `"last candle in the empty lounge"` | Swung 116 BPM Smoke Jazz (`D dorian`, blues bends) | [05_smoke_jazz_club.json](05_smoke_jazz_club.json) |
| 06 | `06 CLASSICAL` | `"rain on the cracked conservatory glass"` | Chamber Classical (`D harmonic minor`, drums muted) | [06_chamber_classical.json](06_chamber_classical.json) |
| 07 | `07 AMBIENT` | `"3 AM ash snow, I can't sleep"` | Japanese `D hirajoshi` Ambient + Just Intonation shimmer | [07_ash_ambient_koto.json](07_ash_ambient_koto.json) |
| 08 | `08 DRONE` | `"just the reactor hum keeping the frost back"` | Deep subterranean `C in-sen` Drone (58 BPM) | [08_monolith_drone.json](08_monolith_drone.json) |

---

## Combined Pairs (`demo_pairs.jsonl`)
See [demo_pairs.jsonl](demo_pairs.jsonl) for the exact `{"input": "...", "output": "{...}"}` training/inference format matching `distil/dj_train.jsonl`.
