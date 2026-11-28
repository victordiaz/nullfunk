# F13 Espresso — First Experiments

**Date:** 2026-11-28
**Tool:** F13 Espresso API (OpenAI-compatible, model `espresso`), Python 3 standard library
**Files:** [`espresso.py`](espresso.py) · [`run_batch.py`](run_batch.py) · [`build_viewer.py`](build_viewer.py) · [`out/index.html`](out/index.html)

The first test of the F13 Espresso API. You send words and get back **one editable SVG**: drawings,
labelled technical illustrations, diagrams, charts, maps and mind maps. We sent 12 requests and
built a viewer page to see what the output can do: fade into a photo, redraw stroke by stroke, and
pull parts apart.

![Viewer](assets/viewer.png)

---

## Contents

- [How it works](#how-it-works)
- [What we did (timeline)](#what-we-did-timeline)
- [The 12 requests](#the-12-requests)
- [The viewer](#the-viewer)
- [Findings](#findings)
- [How to run](#how-to-run)
- [Security](#security)

---

## How it works

```mermaid
flowchart LR
  A["Prompt<br/>'an air source heat pump'"] --> B["POST /v1/chat/completions<br/>model: espresso<br/>labels · language · photo"]
  B --> C["SVG<br/>one &lt;g data-component-id&gt; per part<br/>each part named in a comment"]
  B -. "photo: true" .-> D["PNG photo<br/>lines up exactly with the drawing"]
  C --> E["build_viewer.py → out/index.html"]
  D --> E
```

The request is a normal chat completion with three extra fields:

| Field | Effect |
|---|---|
| `labels: true` | adds text labels with leader lines (e.g. ~40 parts on the solar house) |
| `language: "de"` | labels in that language |
| `photo: true` | also returns a photo-realistic PNG (`generated_image.image.b64_json`) aligned with the drawing |

Each part of a drawing arrives as its own group, `<g id="component-N" data-component-id="N">`, with a
**part name in an SVG comment** (`<!--coil-->`, `<!--needle-->`, `<!--petal-->`…). Those names are
what made the [OP-1 visuals](../op1-visuals/README.md) possible.

---

## What we did (timeline)

1. Read the F13 API PDF and wrote a tiny client ([`espresso.py`](espresso.py)) with retry on 429/502/504.
2. Wrote 12 requests covering the hackathon partners (Reonic site visit, maps, charts, creative) in [`run_batch.py`](run_batch.py); they ran 2 at a time.
3. Saved every SVG (and PNG when `photo: true`) to [`out/`](out), plus timing in [`out/meta.json`](out/meta.json).
4. Built a single self-contained viewer page ([`build_viewer.py`](build_viewer.py) → [`out/index.html`](out/index.html)) with three tools per card.

---

## The 12 requests

| # | Name | Request | Options | Time |
|---|---|---|---|---|
| 1 | `house_solar` | a detached family house with solar panels on the roof and a heat pump beside it | labels, photo | 36.6 s |
| 2 | `heatpump_de` | an air source heat pump outdoor unit | labels, German | 44.0 s |
| 3 | `heatpump_diagram` | diagram of how an air source heat pump works | photo | 6.9 s |
| 4 | `fusebox` | a residential electrical fuse box, door open | labels | 12.7 s |
| 5 | `sitevisit_flow` | flowchart of a solar installer site visit | — | 2.1 s |
| 6 | `roof_pie` | donut chart of roof area by orientation | — | 1.5 s |
| 7 | `berlin_map` | map of Berlin with the TV Tower, Brandenburg Gate and Tempelhof Field | — | 5.5 s |
| 8 | `energy_line` | line chart of a home's solar output by hour | — | 1.8 s |
| 9 | `robot_photo` | a friendly toy robot | photo, labels | 14.2 s |
| 10 | `synth` | a modular synthesizer with patch cables | labels | 16.5 s |
| 11 | `ear` | the human ear, labelled | photo | 2.5 s |
| 12 | `dream_mindmap` | mind map of a dream | — | 1.8 s |

All 12 succeeded. Diagrams and charts take 1.5–7 s. Labelled illustrations take 12–44 s.

| Labelled illustration | Diagram | Chart |
|---|---|---|
| ![](out/house_solar.svg) | ![](out/sitevisit_flow.svg) | ![](out/roof_pie.svg) |
| ![](out/synth.svg) | ![](out/berlin_map.svg) | ![](out/energy_line.svg) |

---

## The viewer

[`out/index.html`](out/index.html) is one file with all SVGs and photos inlined. Each card has:

- **slider** (cards with a photo): fades the drawing into its photo. The two line up exactly.
- **trace:** redraws the picture stroke by stroke (`stroke-dasharray` animation).
- **explode:** pushes every component away from the centre while the labels stay put.

---

## Findings

- **Editable parts:** drawings arrive split into up to ~200 named components, so they can be animated, recoloured or rigged part by part.
- **Photo alignment:** `photo: true` returns a PNG that sits exactly under the SVG, so a sketch-to-photo fade works with no alignment step.
- **Reonic fit:** the solar-house drawing, fuse box, site-visit flowchart and roof-orientation chart can be used for a site-visit app as they are.
- **Speed:** charts and diagrams are fast enough for live UI. Labelled illustrations (12–44 s) should be generated ahead of time or cached.

---

## How to run

```bash
cd labs/f13-espresso
export F13_API_KEY=...            # from .env, never committed
python3 espresso.py "a cassette tape" > tape.svg     # one drawing
python3 run_batch.py                                  # the 12 experiments → out/
python3 build_viewer.py                               # → out/index.html
```

## Security

The API key is read only from the environment (`F13_API_KEY`, or `ESPRESSO_API_KEY` as a fallback).
It is never written to disk or committed; see [`.env.example`](../../.env.example).
