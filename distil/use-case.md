# Distil Labs Use Case — NULLFUNK NF-01 Autonomous Radio DJ

## 1. Task in One Sentence
Given the current radio state and a listener prompt or `AUTO-DJ SHIFT` cue, emit a compact (~150-token) strict JSON `DjDirective` that steers the endless procedural Rust audio engine of **NULLFUNK NF-01** — a 100% offline post-apocalyptic autonomous radio-synth.

## 2. Why `DjDirective` Beats Raw Note-by-Note MIDI Generation
Generating raw 4-bar MIDI JSON (~800–1,500 tokens) with a small local model is slow (4–12 seconds on laptop CPU), brittle (easy to drift out of key or hit token limits), and stops after 4 bars.

By separating concerns:
- The **Rust Procedural Audio Engine** handles sample-accurate rhythm, Euclidean/Markov variation, in-scale modal harmony, polyphonic synthesis, and post-apocalyptic radio DSP (FM static, crackle, tape wear, dub delay, lush reverb) **forever without repeating**.
- The **Distil Labs Fine-Tuned SLM (`Qwen3.5-0.8B` / `Qwen3.5-2B`)** acts as the **Autonomous Radio Station DJ**, emitting a crisp ~150-token `DjDirective` JSON object in **<300 ms on laptop CPU** with **near-100% schema validity**.

## 3. Unified Train-vs-Serve Input Format
Both `distil/dj_train.jsonl` and live inference (`labs/audio-engine/src/llm/mod.rs`) use the exact same two-line prompt format and verbatim system prompt:

```text
State: <freq> MHz | <genre> | <bpm> BPM | <key> | energy=<e> | weather=<w>
Request: <survivor prompt or AUTO-DJ SHIFT cue>
```

Prompt families:
1. **Emotional Survivor Prompts:**
   - `"It's 3 AM and I can't sleep"`
   - `"Just stay quiet with me while the storm passes"`
   - `"Need focus to repair the water filter"`
   - `"Something warm and hopeful, remind me of before"`
2. **Wasteland Weather & Ionosphere Cues:**
   - `"It's raining ash outside, give me warm dusty lo-fi with heavy tape wear"`
   - `"Solar storm Kp=7 hitting the ionosphere, ride the interference with frantic drum and bass"`
   - `"Cold dawn over rusted cranes, slow luminous ambient with zero drums"`
3. **Tactical Single-Station Edits:**
   - `"Drop the drums and sink us underwater for a minute"`
   - `"Stay on this station, strip it back to just chords and echo"`
   - `"Keep this channel, just open up the room and let it breathe"`
4. **Autonomous DJ Shift Prompts (`AUTO-DJ SHIFT`):**
   - `"AUTO-DJ SHIFT evolve into a darker dub-techno comedown"`
   - `"AUTO-DJ SHIFT lift smoothly into a warm sunlit house groove"`

## 4. Canonical 14-Station FM Band Map
| MHz | Genre | MHz | Genre |
| --- | --- | --- | --- |
| `88.1` | `ambient` | `98.5` | `house` |
| `89.7` | `classical` | `100.1` | `melodic-techno` |
| `91.3` | `lofi-hiphop` | `101.7` | `synthwave` |
| `92.8` | `jazz` | `103.2` | `rock` |
| `94.2` | `berlin-techno` | `104.8` | `trap` |
| `95.6` | `dub-techno` | `106.3` | `dubstep` |
| `97.1` | `acid-house` | `107.7` | `drum-and-bass` |

## 5. Output (`DjDirective` — Strict Raw JSON)
Single raw JSON object matching `labs/audio-engine/src/schema.rs::DjDirective` (**no markdown fences, no commentary**):
- `station_name`: non-empty string (`<= 64` chars)
- `dj_log`: non-empty string (`<= 200` chars) — human, haunting, understated in-world shortwave transmission (never narrating BPM, filter cutoff, or resonance)
- `genre`: one of the 14 canonical kebab-case slugs above
- `frequency_mhz`: float `87.5..=108.0`
- `bpm`: integer `55..=180`
- `key`: string (including modal scales: `"F minor"`, `"C major"`, `"D dorian"`, `"E phrygian"`, `"F lydian"`, `"C mixolydian"`, `"A minor pentatonic"`, `"Eb major"`)
- `energy`, `mutation_rate`, `radio_static`, `tape_wear`, `delay_mix`, `reverb_mix`: float `0.0..=1.0`
- `filter_mode`: `"low_pass" | "high_pass" | "band_pass" | "notch"`
- `filter_cutoff`: float `80.0..=18000.0`
- `filter_resonance`: float `0.0..=0.85`
- `transition_bars`: integer `1..=8`
- `muted_roles`: array of `"drums" | "bass" | "chords" | "pad" | "arp" | "lead" | "dub-stab"`

## 6. Seed Examples
- **`distil/dj_train.jsonl`**: 22 hand-crafted, Rust-schema-validated `DjDirective` seed examples (`{"input": "...", "output": "..."}`) covering all 14 genres on the canonical band map, all 4 filter modes, modal scales, emotional survivor prompts, wasteland weather cues, tactical single-station edits, and smooth `AUTO-DJ SHIFT` transitions.
- **`distil/train.jsonl`**: Preserved untouched for legacy `MusicPattern` schema tests.

## 7. Starting Data
No existing dataset — bootstrapping test set (100–120 rows) and synthetic training set (1,500 rows + targeted top-ups) directly on the Distil Labs platform from `distil/dj_train.jsonl`.

## 8. Costly Mistakes to Avoid
1. Wrapping JSON in ````json ... ```` code fences or adding conversational text before/after the object.
2. Emitting out-of-range floats (e.g. `filter_resonance > 0.85`, `frequency_mhz` outside `87.5..=108.0`, `bpm` outside `55..=180`).
3. Using invalid enum strings for `genre`, `filter_mode`, or `muted_roles`.
4. Ignoring tactical requests (e.g. changing stations when asked to drop drums, or leaving `radio_static` low during a Kp=7 solar storm).
5. Narrating technical DSP/tempo terms in `dj_log` instead of staying in-world.
6. Exceeding character caps (`station_name > 64` chars, `dj_log > 200` chars).

## 9. Target Laptop Hardware & Student Size
- **Laptop:** MSI Prestige 15 A10SC · Intel i7-10710U (6c/12t) · 31 GiB RAM · GTX 1650 Mobile
- **Target Students:** Train **`Qwen3.5-0.8B`** (~520 MB at `Q4_K_M`, **<200 ms** on laptop CPU!) and **`Qwen3.5-2B`** (~1.2 GB at `Q4_K_M`, **<300 ms** on laptop CPU) in parallel. Inference runs at `temperature: 0.35` for deterministic JSON reliability with zero internet access.
