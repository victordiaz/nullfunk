# Voice Lab — Victor & Imanol

**Date:** 2026-11-28
**Tool:** [Chatterbox](https://github.com/resemble-ai/chatterbox) (Resemble AI, pinned at `5de7a54`) · Python 3.11 via `uv` · vanilla HTML/JS, no build step
**Files:** [`index.html`](index.html) (the lab) · [`../../tools/chatterbox_server.py`](../../tools/chatterbox_server.py) (the local TTS server) · `voices/` (reference clips, private, gitignored)

A one-page lab for trying the two presenter voices side by side, for the holographic
presenters next to the NF-01 radio. You type a line, set the knobs, and press
**Speak as Victor**, **Speak as Imanol** or **Both · A/B**. Chatterbox clones each voice
from a ~15 s reference clip, **on this machine**: once the models are downloaded it needs
no internet, so it keeps the project's offline-first rule.

![Voice lab](docs/voice-lab.png)

## Contents

- [How it works](#how-it-works)
- [What we did (timeline)](#what-we-did-timeline)
- [The reference clips](#the-reference-clips)
- [The lab](#the-lab)
- [Knobs](#knobs)
- [Server API](#server-api)
- [Findings](#findings)
- [How to run](#how-to-run)
- [Folder layout](#folder-layout)
- [Security and private data](#security-and-private-data)
- [Known issues and ideas](#known-issues-and-ideas)

## How it works

```
index.html ──POST /tts {text, reference: "clip:victor.wav", knobs}──▶ chatterbox_server.py
     ▲                                                                     │
     └──────────────────────── WAV + X-Seconds ◀── Chatterbox (turbo | multilingual)
                                                        ▲
                                         labs/voice-lab/voices/victor.wav (reference)
```

1. The server loads a Chatterbox model the first time it is asked for it (turbo or multilingual).
2. Each request names a reference clip. Chatterbox conditions on that clip's voice and speaks the text.
3. The lab gets a WAV back, plays it, and lists it as a take with its generation time and a download link.

## What we did (timeline)

1. Copied `chatterbox_server.py` from our earlier project (*little big questions*) into `tools/`.
2. Checked both team recordings (`labs/3d-viewer/references/audio_{victor,imanol}.m4a`):
   loudness, silences and a Whisper transcript (see [Findings](#findings)).
3. Cut a ~15 s clean, loudness-matched reference clip from each.
4. Adapted the server for this repo: voices folder `labs/voice-lab/voices/`, serves the lab at `/`,
   plays the references at `/clips/<name>`, CORS for the 3D viewer, and input caps and clamps.
5. Built the lab page: two voice cards, shared text and knobs, presets, A/B and a takes list.
6. First run on an M2 MacBook (CPU): the first take took **87 s** (it loads the model), the second **30 s**.

## The reference clips

| Voice | Clip | Source | Cut | Loudness |
|---|---|---|---|---|
| Victor | `voices/victor.wav` | `audio_victor.m4a` (1:58) | 0.9 s – 15.3 s | −17.9 LUFS |
| Imanol | `voices/imanol.wav` | `audio_imanol.m4a` (2:04) | 0.8 s – 15.6 s | −17.6 LUFS |

Processing: high-pass at 70 Hz, `loudnorm` to −16 LUFS, 50 ms fade-in and 150 ms fade-out,
then 24 kHz mono WAV. Chatterbox only uses the first ~10 s of a reference anyway.

Any wav/mp3/m4a/flac/ogg dropped into `voices/` shows up in each card's clip menu.

## The lab

- **Voice cards:** pick a reference clip, listen to it, and speak as that voice.
- **Both · A/B:** generates Victor, then Imanol (the server makes one take at a time), then plays them back to back.
- **Presets:** station ID, the tagline, night shift, hype, a question (for intonation) and a Spanish line (switches to multilingual).
- **Takes:** the newest is on top, with audio length, generation time, the knobs used and a WAV download.
- **Status light:** checks `/voices` every 15 s and shows how to start the server when it is down.

## Knobs

| Knob | Range | What it does |
|---|---|---|
| Model | turbo / multilingual | turbo is English only and faster; any other language goes to multilingual |
| Language | en, es, de, fr, it, pt | multilingual supports 23 languages; add more options in `index.html` |
| Exaggeration | 0.25–2 | emotion and intensity (**multilingual only**) |
| CFG weight | 0–1 | pacing: lower is slower and more deliberate (**multilingual only**) |
| Temperature | 0.1–1.5 | how much takes vary |

## Server API

| Method | Path | |
|---|---|---|
| GET | `/` | the lab page |
| GET | `/voices` | the clips in the voices folder (JSON) |
| GET | `/clips/<name>` | one clip, for the reference player |
| POST | `/tts` | `{text, language, reference, model, exaggeration, cfg_weight, temperature}` → WAV, generation time in `X-Seconds` |

`reference` is `"clip:<name in voices/>"` or an http(s) URL, downloaded once into `voices/.downloads/`.
Env: `CHATTERBOX_PORT` (8004), `CHATTERBOX_VOICES` (voices folder), `CHATTERBOX_DEVICE` (`cpu` on a Mac, `cuda` when present), `HF_TOKEN` (optional).

## Findings

- **Same script, fair comparison.** Both recordings are clean mono 48 kHz AAC in English (Whisper: 0.96 / 0.95),
  with both people reading the same "harbor morning" text.
- **Imanol's recording is ~3 LU quieter** (−19.2 vs −16.2 LUFS), so the clips are loudness-matched.
- **Imanol slips once around 75–88 s** ("…the thousand things we have finished. We haven't finished yet"),
  so his clip comes from the clean opening.
- **Turbo ignores Exaggeration and CFG weight.** The server log warns
  *"CFG, min_p and exaggeration are not supported by the Turbo version"*. Use multilingual to hear them.
- **Speed on CPU (M2):** ~87 s for the first take (it loads the model), ~30 s after that for a short sentence.
  An earlier test found the Mac's GPU (MPS) slower than its CPU for Chatterbox, so CPU is the default.

## How to run

```bash
uv run tools/chatterbox_server.py      # first run installs deps + downloads models (a few GB)
open http://localhost:8004              # the lab is served from "/"
```

You can also open `index.html` straight from disk: it then talks to `http://localhost:8004`.

Recreating the reference clips on a fresh checkout (they are not in git):

```bash
cut() { ffmpeg -y -ss $2 -to $3 -i labs/3d-viewer/references/audio_$1.m4a \
  -af "highpass=f=70,loudnorm=I=-16:TP=-1.5:LRA=11,afade=t=in:d=0.05,areverse,afade=t=in:d=0.15,areverse" \
  -ar 24000 -ac 1 labs/voice-lab/voices/$1.wav; }
cut victor 0.9 15.3
cut imanol 0.8 15.6
```

## Folder layout

```
labs/voice-lab/
├── README.md
├── index.html          the lab (served by the server at "/")
├── docs/voice-lab.png  screenshot
└── voices/             reference clips: private, gitignored (only .gitkeep is committed)
    ├── victor.wav
    └── imanol.wav
tools/chatterbox_server.py   local Chatterbox TTS server (port 8004)
```

## Security and private data

- **The voice recordings are private.** `labs/3d-viewer/references/` and `labs/voice-lab/voices/*` are
  gitignored and were never committed. Get them from the team.
- The server listens on **127.0.0.1 only**.
- Untrusted input is capped and clamped: 64 KiB request body, 1000-character text, Exaggeration 0–2,
  CFG 0–1, Temperature 0.05–2. Clip names can't leave the voices folder (no path traversal).
- No keys in code: `HF_TOKEN` (optional) comes from the environment or `.env` (see `.env.example`).

## Known issues and ideas

- Slow on CPU. A CUDA machine, or MLX when Chatterbox supports it, would make live presenter lines practical.
- Hook it to the 3D viewer: the hologram presenters could speak the DJ's `dj_log` lines from `DjDirective` (CORS is already on).
- Try livelier reference passages (e.g. the question at 22–34 s) and compare how much the clip changes the voice.
- Pre-render a set of station IDs per voice for the demo, so nothing waits on generation.
