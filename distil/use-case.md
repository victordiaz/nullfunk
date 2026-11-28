# Distil Labs Use Case — Offline Real-Time MIDI Composer

## 1. Task in One Sentence
Given a natural-language musical prompt (style/genre, mood, optional BPM, key, and energy), generate a complete, musically coherent multi-track MIDI pattern as strict JSON (`MusicPattern`) ready for immediate playback by our Rust synth engine.

## 2. Input
A short user prompt describing the desired musical loop, optionally enriched with style notes (e.g., from Tavily):
- Example: `"Dark Berlin warehouse techno, 134 BPM, F minor, driving acid bassline and hypnotic hats"`
- Example: `"Warm rainy lo-fi hip-hop beat, 82 BPM, C major, jazzy seventh chords and dusty swing drums"`
- Example: `"Retro 80s synthwave driving chorus, 110 BPM, A minor, pulsing octave bass and bright arp"`

## 3. Output
Strict JSON object matching `src/schema.rs` (`MusicPattern`) with **no markdown code fences and no extra text**:
- `title`: short evocative track title (string)
- `style`: lowercase kebab-case genre slug (string)
- `bpm`: integer in `60..=180` matching the genre
- `key`: musical key string (e.g. `"F minor"`, `"C major"`)
- `bars`: integer (`2` or `4`)
- `steps_per_bar`: integer (`16`)
- `tracks`: array of 3–4 tracks (`drums`, `bass`, `chords`, optional `lead`/`arp`/`pad`), each with:
  - `name`: string
  - `instrument`: `"drums" | "bass" | "chords" | "lead" | "pad" | "arp"`
  - `channel`: `0..=15` (`9` for drums)
  - `notes`: array of `{ "step": int, "pitch": int, "velocity": int, "duration_steps": int }`

## 4. Seed Examples
See `distil/train.jsonl` (3 hand-crafted, music-theory-verified patterns: `berlin-techno`, `lofi-hiphop`, `synthwave`).

## 5. Starting Data
No existing dataset — bootstrapping test set (100–120 rows) and synthetic training set (1,500 rows + targeted top-ups) directly on the Distil Labs platform.

## 6. Costly Mistakes to Avoid
1. Wrapping JSON in ````json ... ```` code fences (breaks strict JSON parsing).
2. Out-of-range MIDI values (`pitch < 0` or `> 127`, `velocity < 1` or `> 127`, `step >= bars * steps_per_bar`).
3. Wrong drum channel (drums must use `channel: 9` and GM drum pitches: `36` kick, `38` snare, `39` clap, `42` closed hat, `46` open hat).
4. Musically empty or degenerate loops (e.g., only 2 notes total, or dissonant random pitches outside the requested key/scale).
5. Wrong BPM for the requested genre (e.g., 80 BPM for Drum & Bass or 174 BPM for Lo-Fi).

## 7. Target Laptop Hardware & Student Size
- **Laptop:** MSI Prestige 15 A10SC · Intel i7-10710U (6c/12t) · 31 GiB RAM · GTX 1650 Mobile
- **Target Students:** Start with `Qwen3.5-2B` (~1.2 GB at `Q4_K_M`) and `Qwen3.5-4B` (~2.5 GB at `Q4_K_M`) in parallel; pick the best speed/musicality tradeoff for sub-second-to-few-second local generation.
