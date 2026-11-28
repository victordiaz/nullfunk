# Mood -> MIDI ($15 test run)

Backend: distil CLI 0.43.0, account victormdb@gmail.com, balance $50.00 at start. Budget cap: $15.
Earlier draft (site-visit checklist, D `779b7575-f824-40bc-9e15-9574a3757f88`) dropped: Victor chose a musical task.

## Task
Mood/situation text (EN/ES) -> compact JSON piece (tempo, key, 2-4 tracks of [pitch, start, dur, vel]); `to_midi.py` writes .mid.
Student Qwen3.5-2B, teacher zai.glm-5.3-low-thinking, graded judge (8 musical/validity criteria; reference is only a format example).

## Dataset lineage
- D0 root-v1 `6a2db6aa-c885-40b7-8529-dae8b4274f95`: 3 hand-written seed train rows (rain/energized, sunny/lazy, night/anxious). Free.

## Prices (dry runs)
- Test generation 128 rows on D0: $1.68
- Train generation on D0: 500 rows $6.55, 1000 rows $13.09

## Decisions
- Waiting for Victor's go (gate 1). Nothing billed yet.
- D1 test-gen `d18b4adf-a7b0-45bc-9916-d7694a4bda3c` from D0, 128 rows, est $1.68. Submitted 13:17.
- D1 done: 229 test rows (1 note past the last bar), 142 major / 87 minor, 117 with drums, tempo 52-168, ~40 Spanish. Page out/test_set.html (first 30).
- Victor: wants English only + more genres/variety (DnB, electronic, metal...). Chose to continue to teacher eval on D1 first.
- TE1 `cb12aa75-9990-49b0-9502-d01675e2d67f` on D1, est $2.17. Submitted 13:30.
- TE1 done: LLM-as-a-Judge 96.18% (reference-free 96.78%), ROUGE 34%. Judge is lenient: Victor found the songs sound bad and samey, so 96% does not measure musical quality.
- Balance now $200 (hackathon credit added). Spent ~ $3.85 so far.
- Victor: English only, more genres. D2 root-v2 `326c3268-36cc-4ba9-938c-fd7ec567c7df`: 137 English test rows from D1 (system msg stripped), 5 genre seeds (DnB, lo-fi, metal, house, ambient), genre mutator, task desc names genre idioms.
- Train gen dry runs on D2: 300 rows $7.02, 500 rows $11.70.
- Local Mac (M2, 24 GB, 21 GB free disk): llama.cpp upgraded to build 12774, setup in ~/Development/distil-hackathon-run (python-rtmidi failed to build on py3.13, dropped).
- D3 train-gen `59854f32-8e44-4a27-b4c3-b7b2b7f88a2c` from D2, 300 rows, est $7.02. Submitted 13:43.
- D3 done: 314 train rows, tempo 52-178 spread, 158 minor/156 major, 238 with drums, 59 distinct GM programs.
- M1 SLM `d23fdf38-3954-483b-a177-e27f16e8dbb8` Qwen3.5-2B on D3, est $0.23 (910k SFT tokens). Submitted.
- Local Mac disconnected mid-setup (base model download ~2.3/4.5 GB, distil CLI install started).
- M1 done: tuned LLM-as-a-Judge 73.50% (ref-free 79.29%), base Qwen3.5-2B 27.83%. Teacher TE1 96.18% was on D1 (229 rows incl. Spanish), so not exactly the same test set. Balance after: $199.77.
- M1 predictions: 126/137 valid JSON; judge scores mostly 0.75-0.875. Rendered out/student_M1.html (30 rows).
- Local Mac: LoRA copied from VM (Mac distil CLI not authed), merged, f16 GGUF, Q4_K_M 1.2 GB (my-model.gguf). llama-server on :8080 OK. mood.py DnB prompt -> "Rainy Neon Stride" 176 bpm D minor, 4 tracks, 37 s.
