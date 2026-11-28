# Distil Labs — Mood → MIDI Test Run

**Date:** 2026-11-28
**Tool:** distil labs CLI 0.43.0 · teacher `zai.glm-5.3-low-thinking` · student `Qwen3.5-2B` (LoRA) · llama.cpp (build 12774) · Python (`mido`, `openai`) · fluidsynth
**Budget:** $15 workshop test run (about $11 used)

Our first run of the [distil labs hackathon workflow](https://github.com/distil-labs/hackathon/blob/main/hackathon.md),
done before the 15:00 training workshop. The task: you describe your mood and situation in English
(*"it's rainy, i'm energized, walking in the street, drum and bass"*). A small model writes a short
song as JSON, and a script turns it into a `.mid` file that any synth can play. The trained model then ran
**offline on a MacBook (M2, 24 GB)**.

This folder has the task, datasets, scores, scripts and listening pages. **The trained model is not
included:** the LoRA, `*.tar` and `*.gguf` files are gitignored. Download it again with the SLM ID below.

![Piano roll of a song generated offline by the student](out/piano_roll.png)

*"Rainy Neon Stride": the first song the local model wrote (176 bpm, D minor). [Listen (mp3)](out/Rainy_Neon_Stride.mp3) · [.mid](out/Rainy_Neon_Stride.mid)*

---

## Contents

- [Concepts in one minute](#concepts-in-one-minute)
- [The pipeline](#the-pipeline)
- [What we did (timeline)](#what-we-did-timeline)
- [The task and the JSON contract](#the-task-and-the-json-contract)
- [Datasets](#datasets)
- [Scores](#scores)
- [Costs](#costs)
- [Running it locally](#running-it-locally)
- [Listening pages](#listening-pages)
- [Folder layout](#folder-layout)
- [IDs](#ids)
- [Lessons for the real run](#lessons-for-the-real-run)

---

## Concepts in one minute

| Word | Meaning here |
|---|---|
| **Teacher** | A big model (GLM-5.3) that writes example data and sets the target score |
| **Student** | The small model we train (Qwen3.5-2B) so it can run on a laptop |
| **Test set** | The exam: teacher-written moods and songs, never used for training |
| **LLM-as-a-Judge** | A model that grades each answer on 8 rules (valid JSON, tempo fits energy, key fits mood…) |
| **LoRA** | A small trained "patch" (195 MB) added on top of the base model's weights |
| **Epoch** | One pass over all training rows. We used 2; 2–5 is normal for small fine-tunes |
| **GGUF / Q4_K_M** | The llama.cpp file format, quantised to 4-bit: 3.8 GB → 1.2 GB |

---

## The pipeline

```mermaid
flowchart TD
  T["1 · Define the task<br/>job_description.json + hand-made seed songs"] --> U["2 · Upload (free)"]
  U --> TS["3 · Teacher writes the test set ($1.68)"]
  TS --> TE["4 · Teacher evaluation: target score ($2.17)"]
  TE --> TR["5 · Teacher writes 300 training songs ($7.02)"]
  TR --> S["6 · Train student: Qwen3.5-2B LoRA, 2 epochs ($0.23)"]
  S --> R{"7 · Student close to teacher?"}
  R -- "no: more data aimed at its mistakes" --> TR
  R -- "yes / good enough for the test" --> L["8–11 · Download → merge → GGUF → Q4_K_M → llama-server"]
  L --> M["mood.py → song JSON → to_midi.py → .mid → play.py / DAW"]
```

At inference time everything runs on the laptop:

```mermaid
flowchart LR
  A["'rainy, energized,<br/>drum and bass'"] --> B["llama-server :8080<br/>Qwen3.5-2B + LoRA<br/>Q4_K_M · 1.2 GB"]
  B --> C["Song JSON"] --> D["to_midi.py"] --> E[".mid"]
  E --> F["play.py (fluidsynth +<br/>MuseScore General)"]
  E --> G["GarageBand / DAW / synth"]
```

---

## What we did (timeline)

| # | Step | Time | Cost | What happened |
|---|---|---|---|---|
| 0 | Draft task | — | free | First draft was a Reonic site-visit checklist (voice notes → JSON); we dropped it for a music task |
| 1 | Define the task | 15 min | free | Mood/situation text → JSON song with 2–4 tracks; 3 simple seed songs ([`make_seeds.py`](scripts/make_seeds.py)) |
| 2 | Upload `root-v1` | 1 min | free | Seeds, task description and judge rubric ([`dataset-uploads/root-v1`](dataset-uploads/root-v1)) |
| 3 | Test set D1 | 10 min | $1.68 | 229 moods with songs; 142 major / 87 minor, tempos 52–168 bpm, ~40 rows in Spanish |
| — | **Listening feedback** | — | — | *"all text in English; sounds are horrible, more varied, more styles like drum and bass, electronic, metal"* |
| 4 | Teacher eval TE1 | 10 min | $2.17 | Teacher scored **96.2%**, so the judge checks the rules but can't hear quality |
| 5 | `root-v2` | 15 min | free | English only (137 test rows), 5 genre seeds ([`make_seeds_v2.py`](scripts/make_seeds_v2.py)): DnB, lo-fi, metal, house, ambient; genre idioms in the task description; genre mutator |
| 6 | Training set D3 | 12 min | $7.02 | 314 songs: 52–178 bpm, 158 minor / 156 major, 238 with drums, 59 GM instruments |
| 7 | Train M1 | 25 min | $0.23 | Qwen3.5-2B LoRA, 2 epochs, 910k tokens; mean token accuracy ~0.95 |
| 8 | Score M1 | in 7 | free | Student **73.5%** vs base **27.8%**; 126/137 answers were valid JSON |
| 9 | Local deploy | 10 min | free | Merge → f16 GGUF (3.8 GB) → Q4_K_M (1.2 GB) → `llama-server`; first song in 37 s on the M2 |
| 10 | Playback | 10 min | free | [`play.py`](scripts/play.py): fluidsynth + MuseScore General with reverb and chorus ([A/B page](out/soundbank_ab.html)) |

Full run log with all decisions: [`run-log.md`](run-log.md).

---

## The task and the JSON contract

The system prompt is the task description in [`scripts/job_description.json`](scripts/job_description.json); the
model must be sent exactly this at inference time. The model returns raw JSON:

```json
{"title":"Rainy Neon Stride","tempo_bpm":176,"key":"D minor","time_signature":"4/4","bars":4,
 "tracks":[{"role":"drums","channel":9,"notes":[[36,0,0.5,110],[38,1,0.5,100], "..."]},
           {"role":"bass","channel":1,"program":38,"notes":[[38,0,1,100], "..."]}, "..."]}
```

- `tracks[].role` is `chords`, `bass`, `melody` or `drums`; drums always use channel 9, and other tracks use 0–2 with a General MIDI `program`.
- Each note is `[pitch, start_beat, duration_beats, velocity]`.
- **Genre idioms** are written into the prompt: DnB 170–176 bpm with a two-step breakbeat; house/techno 120–130 bpm, four-on-the-floor with off-beat hats; metal with power chords, chugging bass and double kick; lo-fi with swing and seventh chords; ambient with long pads and no drums.
- **The judge (8 rules):** valid structure, channels and programs, tempo fits energy, key fits mood, genre-appropriate instruments and rhythm, melody in key, bass and chords agree, melody shape and resolution.

> This lab uses its own song format, close to the repo's legacy `MusicPattern` contract. The NF-01
> radio uses `DjDirective` (see [`/distil`](../../distil)); the workflow is the same.

---

## Datasets

```mermaid
flowchart LR
  R1["root-v1<br/>3 simple seeds"] -->|"test gen $1.68"| D1["D1 · 229 test rows<br/>(EN + ES)"]
  D1 -->|"teacher eval $2.17"| TE1["TE1 · 96.2%"]
  D1 -->|"keep 137 English rows"| R2["root-v2<br/>5 genre seeds + genre mutator"]
  R2 -->|"train gen $7.02"| D3["D3 · 314 train rows"]
  D3 -->|"train $0.23"| M1["M1 · Qwen3.5-2B LoRA<br/>73.5%"]
```

| Folder | What it contains |
|---|---|
| [`dataset-uploads/root-v1`](dataset-uploads/root-v1) | first seeds, task description and config |
| [`dataset-uploads/root-v2`](dataset-uploads/root-v2) | English-only test set, 5 genre seeds, genre mutators |
| [`data/D1`](data/D1) | downloaded first test set (229 rows) |
| [`data/D3`](data/D3) | downloaded training set (314 rows) and English test set (137 rows) |
| [`data/TE1`](data/TE1) | teacher evaluation predictions with per-row judge scores |
| [`data/M1`](data/M1) | student predictions with scores (`predictions.jsonl`), flattened for rendering (`student.jsonl`) |

---

## Scores

```mermaid
xychart-beta
  title "LLM-as-a-Judge on the test set (%)"
  x-axis ["Base Qwen3.5-2B", "Student M1 (LoRA)", "Teacher GLM-5.3"]
  y-axis 0 --> 100
  bar [27.8, 73.5, 96.2]
```

| Model | LLM-as-a-Judge | Reference-free judge | ROUGE |
|---|---|---|---|
| Base Qwen3.5-2B (untrained) | 27.8% | 30.8% | 23.2% |
| **Student M1 (2B + LoRA)** | **73.5%** | **79.3%** | 31.5% |
| Teacher GLM-5.3 (TE1) | 96.2% | 96.8% | 34.4% |

- **Per-row student scores:** most rows scored 0.75–0.875; 14 rows scored 1.0 and 1 scored 0.
- **Broken JSON:** 11 of 137 answers were invalid, probably long songs cut off mid-way. That's the first thing to fix in the next round.
- **Not quite comparable:** the teacher was scored on D1 (229 rows including Spanish); the student was scored on the 137 English rows.
- **The judge can't hear music:** the teacher's first songs got 96% but sounded bland. Always listen too.

![Student songs page](assets/student_page.png)

---

## Costs

| Item | Dry-run price |
|---|---|
| Test set D1 (128-row target → 229 rows) | $1.68 |
| Teacher evaluation TE1 | $2.17 |
| Training set D3 (300-row target → 314 rows) | $7.02 |
| Student training M1 | $0.23 |
| **Total** | **≈ $11.10** of the $15 budget |

Generating training data is the expensive step: the price is per token and songs are long note lists.
Shorter songs, a more compact note format, or fewer, targeted rows cut it most. On the platform the teacher is fixed
to GLM-5.3 for the hackathon.

---

## Running it locally

Requirements: llama.cpp (`brew install llama.cpp`), Python 3.13, about 15 GB free disk during conversion.

```bash
# 1. download the LoRA (needs `distil auth`) and the hackathon repo's merge script
distil slm download --destination my-model d23fdf38-3954-483b-a177-e27f16e8dbb8 && tar -xf my-model/model.tar -C my-model
git clone --depth 1 https://github.com/distil-labs/hackathon repo
git clone --depth 1 https://github.com/ggml-org/llama.cpp llama.cpp-src
python3 -m venv .venv && .venv/bin/pip install torch transformers peft accelerate openai mido ./llama.cpp-src/gguf-py

# 2. merge → GGUF → 4-bit
.venv/bin/python repo/examples/tools/merge.py my-model my-model-merged
.venv/bin/python llama.cpp-src/convert_hf_to_gguf.py my-model-merged --outfile my-model-f16.gguf --outtype f16
llama-quantize my-model-f16.gguf my-model.gguf Q4_K_M
rm -rf my-model-merged my-model-f16.gguf             # frees ~8 GB

# 3. serve and make music (from labs/distil-mood-to-midi/scripts)
llama-server -m my-model.gguf --jinja --port 8080 --chat-template-kwargs '{"enable_thinking": false}'
.venv/bin/python mood.py "it's rainy, i'm energized, walking in the street, drum and bass" --open
.venv/bin/python play.py                              # newest song in songs/, MuseScore General + reverb
```

`play.py` needs `brew install fluid-synth` and a soundfont in `scripts/soundfonts/` (we used
[MuseScore General](https://ftp.osuosl.org/pub/musescore/soundfont/MuseScore_General/) and GeneralUser GS; they are not committed).

---

## Listening pages

Each page is a single self-contained HTML file with an audio player, `.mid` download and raw JSON for every song:

| Page | Contents |
|---|---|
| [`out/test_set.html`](out/test_set.html) | first 30 rows of the first teacher test set (D1) |
| [`out/train_set.html`](out/train_set.html) | 30 random rows of the genre training set (D3) |
| [`out/student_M1.html`](out/student_M1.html) | 30 student answers on the English test set |
| [`out/soundbank_ab.html`](out/soundbank_ab.html) | GeneralUser GS (dry) vs MuseScore General with reverb |
| [`out/process.html`](out/process.html) | the process summary page we made during the run |

Hand-made seeds: v1 [`seed1`](out/seed1.mp3) · [`seed2`](out/seed2.mp3) · [`seed3`](out/seed3.mp3);
v2 genres [`DnB`](out/v2_seed1.mp3) · [`lo-fi`](out/v2_seed2.mp3) · [`metal`](out/v2_seed3.mp3) · [`house`](out/v2_seed4.mp3) · [`ambient`](out/v2_seed5.mp3).

---

## Folder layout

```
distil-mood-to-midi/
├── README.md
├── run-log.md                 # every job, price, ID and decision, in order
├── dataset-uploads/           # what we uploaded to distil (root-v1, root-v2)
├── data/                      # what distil generated (D1, D3) and predictions (TE1, M1)
├── scripts/
│   ├── job_description.json   # system prompt used in training and at inference
│   ├── to_midi.py             # song JSON → Standard MIDI file
│   ├── mood.py                # sentence → local llama-server → songs/<title>.json + .mid
│   ├── play.py                # .mid → fluidsynth (MuseScore General, reverb, chorus)
│   ├── make_seeds.py          # v1 seeds
│   ├── make_seeds_v2.py       # v2 genre seeds
│   └── build_page.py          # jsonl → listening page
├── out/                       # listening pages, seed audio, demo song, piano roll
└── assets/                    # screenshots for this README
```

## IDs

| What | ID |
|---|---|
| Dropped site-visit draft (root) | `779b7575-f824-40bc-9e15-9574a3757f88` |
| `root-v1` | `6a2db6aa-c885-40b7-8529-dae8b4274f95` |
| D1 test generation | `d18b4adf-a7b0-45bc-9916-d7694a4bda3c` |
| TE1 teacher evaluation | `cb12aa75-9990-49b0-9502-d01675e2d67f` |
| `root-v2` | `326c3268-36cc-4ba9-938c-fd7ec567c7df` |
| D3 training generation | `59854f32-8e44-4a27-b4c3-b7b2b7f88a2c` |
| M1 student (Qwen3.5-2B) | `d23fdf38-3954-483b-a177-e27f16e8dbb8` |

## Lessons for the real run

1. **Seeds set the style:** the teacher copies the hand-made examples. Simple seeds gave bland songs and genre-rich seeds gave varied ones.
2. **Listen as well as score:** the judge measures rules, not musical quality.
3. **Cap output length:** the student's invalid JSON came from long songs. Fewer bars or a compact note format fixes it and makes data generation cheaper.
4. **Iterate on mistakes:** the next step is more data aimed at the student's weak genres, then retrain (steps 5–7) until it reaches the teacher.
5. **Laptop setup ahead of time:** the base model download (4.3 GB) and conversion need time and about 15 GB of free disk.
