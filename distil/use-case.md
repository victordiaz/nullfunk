# Distil Labs Use Case — NULLFUNK NF-01 Autonomous Radio DJ

## 1. Task in One Sentence
Given a listener mood/scene/control prompt or an autonomous `AUTO-DJ SHIFT` state summary, emit a compact (~150-token) strict JSON `DjDirective` that steers the endless procedural Rust audio engine of **NULLFUNK NF-01** — a 100% offline post-apocalyptic autonomous radio-synth.

## 2. Why `DjDirective` Beats Raw Note-by-Note MIDI Generation
Generating raw 4-bar MIDI JSON (~800–1,500 tokens) with a small local model is slow (4–12 seconds on laptop CPU), brittle (easy to drift out of key or hit token limits), and stops after 4 bars.

By separating concerns:
- The **Rust Procedural Audio Engine** handles sample-accurate rhythm, Euclidean/Markov variation, in-scale harmony, polyphonic synthesis, and post-apocalyptic radio DSP (FM static, crackle, tape wear, dub delay, lush reverb) **forever without repeating**.
- The **Distil Labs Fine-Tuned SLM (`Qwen3.5-0.8B` / `Qwen3.5-2B`)** acts as the **Autonomous Radio Station DJ**, emitting a crisp ~150-token `DjDirective` JSON object in **<300 ms on laptop CPU** with **near-100% schema validity**.

## 3. Input
Two primary prompt families:
1. **Listener Mood / Scene / Tactical Control Prompts:**
   - `"It's raining ash outside, give me warm dusty lo-fi with heavy tape wear"`
   - `"Drop the drums for a tense breakdown and sweep the filter down"`
   - `"Solar flare hit the antenna — crank static and launch frantic 172 BPM drum & bass"`
   - `"Quiet sunrise over rusted cranes, slow ambient drone with zero drums"`
2. **Autonomous DJ Shift Prompts (`AUTO-DJ SHIFT`):**
   - `"AUTO-DJ SHIFT from 94.2 MHz berlin-techno 134 BPM energy 0.85 -> evolve into a darker dub-techno comedown"`
   - `"AUTO-DJ SHIFT from 91.3 MHz lofi-hiphop 80 BPM energy 0.38 -> lift into a warm sunlit house groove"`

## 4. Output (`DjDirective` — Strict Raw JSON)
Single raw JSON object matching `src/schema.rs::DjDirective` (**no markdown fences, no commentary**):
- `station_name`: non-empty string (`<= 64` chars)
- `dj_log`: non-empty string (`<= 200` chars)
- `genre`: `"berlin-techno" | "acid-house" | "melodic-techno" | "dub-techno" | "house" | "lofi-hiphop" | "dubstep" | "trap" | "drum-and-bass" | "synthwave" | "rock" | "jazz" | "classical" | "ambient"`
- `frequency_mhz`: float `87.5..=108.0`
- `bpm`: integer `55..=180`
- `key`: string (e.g. `"F minor"`, `"C major"`, `"D minor"`, `"A minor"`, `"G minor"`, `"Eb major"`)
- `energy`: float `0.0..=1.0`
- `mutation_rate`: float `0.0..=1.0`
- `filter_mode`: `"low_pass" | "high_pass" | "band_pass" | "notch"`
- `filter_cutoff`: float `80.0..=18000.0`
- `filter_resonance`: float `0.0..=0.85`
- `radio_static`: float `0.0..=1.0`
- `tape_wear`: float `0.0..=1.0`
- `delay_mix`: float `0.0..=1.0`
- `reverb_mix`: float `0.0..=1.0`
- `transition_bars`: integer `1..=8`
- `muted_roles`: array of `"drums" | "bass" | "chords" | "pad" | "arp" | "lead" | "dub-stab"`

## 5. Seed Examples
- **`distil/dj_train.jsonl`**: 15 hand-crafted, schema-validated `DjDirective` seed examples covering 14 genres, all 4 filter modes, tactical breakdowns, static/tape extremes, and `AUTO-DJ SHIFT` transitions.
- **`distil/train.jsonl`**: Preserved untouched for legacy `MusicPattern` schema tests.

## 6. Starting Data
No existing dataset — bootstrapping test set (100–120 rows) and synthetic training set (1,500 rows + targeted top-ups) directly on the Distil Labs platform from `distil/dj_train.jsonl`.

## 7. Costly Mistakes to Avoid
1. Wrapping JSON in ````json ... ```` code fences or adding conversational text before/after the object.
2. Emitting out-of-range floats (e.g. `filter_resonance > 0.85`, `frequency_mhz` outside `87.5..=108.0`, `bpm` outside `55..=180`).
3. Using invalid enum strings for `genre`, `filter_mode`, or `muted_roles`.
4. Ignoring tactical requests (e.g. leaving `"drums"` unmuted when the listener asked to drop the drums, or leaving `radio_static` low during a solar flare).
5. Exceeding character caps (`station_name > 64` chars, `dj_log > 200` chars).

## 8. Target Laptop Hardware & Student Size
- **Laptop:** MSI Prestige 15 A10SC · Intel i7-10710U (6c/12t) · 31 GiB RAM · GTX 1650 Mobile
- **Target Students:** Train **`Qwen3.5-0.8B`** (~520 MB at `Q4_K_M`, **<200 ms** on laptop CPU!) and **`Qwen3.5-2B`** (~1.2 GB at `Q4_K_M`, **<300 ms** on laptop CPU) in parallel. Because `DjDirective` is only ~150 output tokens, even the tiny 0.8B student achieves near-100% JSON reliability and instant live-radio responsiveness with zero internet access.
