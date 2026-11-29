# 3D Viewer: NF-01 Radio

**Date:** 2026-11-28 · NF-01 scene swap 2026-11-29
**Stack:** Vite 8 · React 19 · TypeScript · three.js 0.187 via React Three Fiber 9 (drei, postprocessing) · leva
**Source scene:** [`../3d-model/nf01`](../3d-model/nf01) (Blender 5.2, Cycles), exported by [`export_viewer.py`](../3d-model/nf01/export_viewer.py)

An interactive web viewer of the NF-01: a brushed-gunmetal wedge with a 3:2
screen, two knurled knobs (TUNE, VOLUME) and six translucent preset keys, on
a tiled studio floor. It is lit in real time by a copy of the Blender studio
rig (no bake), its screen is drawn live from the radio generator's state, and
its controls work: the knobs turn with detent clicks, the keys press into
their wells, click and glow from inside.
Two holographic presenters, Victor and Imanol, stand at either end of the
radio and explain it in a narrated tour, with slow camera moves and subtitles.

![Hero view](docs/viewer-hero.png)

| Narrated tour | Detail (recording) |
|---|---|
| ![Victor and Imanol presenting the radio, with a subtitle](docs/viewer-tour.jpg) | ![Detail with REC on](docs/viewer-detail-rec.png) |

---

## Contents

- [Run it](#run-it)
- [What you can do](#what-you-can-do)
- [How it matches the Cycles renders](#how-it-matches-the-cycles-renders)
- [The live screen](#the-live-screen)
- [Connecting the real radio generator](#connecting-the-real-radio-generator)
- [Holographic presenters](#holographic-presenters)
- [Narrated tour](#narrated-tour)
- [Making a presenter](#making-a-presenter)
- [Debug panel](#debug-panel)
- [Project structure](#project-structure)
- [Regenerating the assets from Blender](#regenerating-the-assets-from-blender)
- [Assets and licences](#assets-and-licences)
- [Known limitations / next steps](#known-limitations--next-steps)

---

## Run it

```bash
cd labs/3d-viewer
npm install
npm run dev          # http://localhost:5173
npm run build        # type-check + production build into dist/
```

Everything the page loads lives in `public/` (about 33 MB: the scene GLB,
the HDR probe, the presenter model, sounds, font and reference renders), so
it works offline.

---

## What you can do

| Control | Action |
|---|---|
| **▶ Tour** (top bar) | Starts the narrated tour from the beginning (it also runs on load): the camera follows the narration and subtitles appear over the view. |
| **Camera presets** (top bar) | Hero, Detail, Top down, Low angle and Side come from `export_viewer.py` (Hero is the Blender `Cam_Hero`, fitted to the product reference); Presenters frames the device with both figures. Picking one stops the tour; the camera glides between presets. |
| Drag / scroll / right-drag on empty space | Orbit, zoom, pan |
| **Knobs** | Drag (up or right turns clockwise; hold Shift for fine control) or scroll over a knob. Detent clicks. |
| **Keys 1–6** | Station presets. The key sinks 2.8 mm into its well with a click, flashes, and the selected preset stays softly lit with its LED dot; the screen's preset strip follows. |
| Depth of field / Display glow | Bottom bar toggles |
| **Compare with Cycles** | Fades the matching Cycles render over the live view (same framing) |

The knobs map to the device's printed labels:

| Knob | Label | Drives |
|---|---|---|
| `Knob0` (chrome, diamond knurl) | TUNE | `frequency_mhz` (87.5–108.0, 0.1 MHz detents) |
| `Knob1` (black, straight knurl) | VOLUME | Volume (meters, waveform level, ticker) |

| Key | Preset |
|---|---|
| 1 · 2 · 3 | 95.1 BUNKER 04 TECHNO · 96.5 ACID FALLOUT · 93.7 SUBWAY DUB |
| 4 · 5 · 6 | 100.7 NEON WASTELAND · 92.3 RUINS JAZZ · 88.1 ASHES AMBIENT |

(`PRESETS` in [`src/radio/stations.ts`](src/radio/stations.ts).)

---

## Lighting (real time, no bake)

The NF-01 scene is not baked: every surface is a plain PBR material
(`GLTF_*`, written by `export_viewer.py`) and `Viewer.tsx` rebuilds the
Blender studio rig in three.js:

| Blender (`nf01_scene.blend`) | Viewer (`StudioLights`) |
|---|---|
| `Light_TopSoftbox` key on the camera's right | shadow-casting directional key (soft PCF shadows) |
| `Light_ReflectionPanel` card along the hero mirror angle | `RectAreaLight` 3 × 1.6 m behind-right, so the brushed top reads silver |
| `Light_RimBack` | cool directional rim from behind-left |
| `studio_small_09` HDRI (Poly Haven) | same HDRI (1K) as the environment for reflections |
| contact shadow from Cycles | drei `ContactShadows` under the device |

All of it is tunable under **Debug → Studio**. The colour pipeline is
unchanged: Blender's AgX view transform as a 33³ LUT (exposure 0 EV).
Fog fades the edges of the 3 m tiled floor into the background.

## The live screen

The display is a 2400 × 1600 (3:2) canvas, mapped 1:1 onto the 180 × 120 mm
screen under a real-time glass cover, and redrawn every frame from the radio
store. The default **NF-01** layout is designed for it: station header, big
frequency, a mirrored bar waveform (the look of the product render), L/R
meters, a preset strip that mirrors the six keys, and the DJ-log ticker, in
the **Amber** palette. The older strip layouts below were made for a
2048 × 448 display; they are drawn offscreen and letterboxed (Debug → Display):

![Display layouts](docs/display-layouts.png)

| Layout | Idea |
|---|---|
| **Classic** | Big frequency + info panel; its page (station / scope / mix) is picked with the Band knob |
| **Spectrum** | 48-band analyser (real DFT of the scope waveform) with peak hold and L/R meters |
| **Tuning dial** | Analogue dial with every station marked and a glowing needle |
| **Terminal** | Monospaced readout of the generator state, typed-out log line, CRT scanlines |
| **Minimal** | Huge station name (scrolls if long) with a section progress line |
| **Phosphor** | XY oscilloscope (Lissajous of the waveform) with afterglow trails |

Palettes: LCD green, Amber, Ice, VFD cyan, Red alert, White.

To add a layout, write a `(frame) => void` function in
[`src/radio/screen.ts`](src/radio/screen.ts) and register it in `LAYOUTS`. It
appears in the debug panel automatically.

---

## Connecting the real radio generator

[`src/radio/store.ts`](src/radio/store.ts) defines `RadioSnapshot` with the
**same snake_case fields as `RadioSnapshot` in `src/engine/live.rs`**. A
snapshot serialized by the engine can be pushed in unchanged:

```ts
import { radio } from './radio/store';

// e.g. from a WebSocket or an MCP call that returns the engine's RadioSnapshot
socket.onmessage = (e) => radio.setSnapshot(JSON.parse(e.data));
```

Once a real snapshot arrives, the mock generator stops. The station table
and the signal-strength formula in
[`src/radio/stations.ts`](src/radio/stations.ts) are ports of
`RADIO_STATIONS` and `station_for_frequency` in `src/engine/generator.rs`;
keep them in sync. The control-to-engine direction (sending tune, energy and
other commands back) isn't wired yet: `radio.setControl` / `radio.tune`
are the places to add it.

---

## Holographic presenters

Two 18 cm figures on projector pucks, one at each end of the radio: **Victor**
at the knob end, **Imanol** at the speaker end (positions in `SPOTS`,
`src/tour.ts`).

- **Models:** Meshy AI characters, ~10k triangles each with a base-colour
  texture, rigged by Meshy on a Mixamo skeleton with 10 motion-capture clips
  from its animation library: Big Wave Hello, Stand and Chat, Talk
  Passionately, Talk with Left Hand Raised, Talk with Hands Open, Talk with
  Right Hand Open, Listening Gesture, Agree Gesture, Shrug, Idle. See
  [Making a presenter](#making-a-presenter).
- **Explain mode** (the default animation): each figure follows the tour
  narration. The speaker talks with gestures and presents the radio, the
  listener turns toward them and listens or agrees. Clips cross-fade and are
  matched by name, so other clips can be swapped in.
- **Staying on the puck:** mocap clips carry the actor's floor position (some
  stand 0.5 m off centre), so the viewer removes the hips' horizontal offset
  and drift at load and keeps the sway.
- **Gesture:** after each animation frame, the arm nearest the radio is
  aimed at a point above the device, faded in and out as the presenting turn
  changes. It points correctly wherever the figure stands (Rigify and Mixamo
  bone names are both recognised).
- **Look:** a custom shader that works with the rig's skinning, with an edge
  glow (fresnel), world-height scanlines, a sweeping band, flicker, glitch
  slices and a fade at the feet, mixed with the model's own colours. The puck
  has a glowing ring, a light pool on the floor, a beam (which fades near the
  camera so close-ups stay clean) and rising particles.
- **Placement:** they stand on the studio floor 27 cm either side of the
  NF-01's centre (`SPOTS` in `src/tour.ts`), 22 cm tall by default.

---

## Narrated tour

`src/tour.ts` holds one timeline (`NARRATION`, ~80 s, looping) that drives
the presenters, the camera and the subtitles. Each line sets:

| Field | Meaning |
|---|---|
| `speaker`, `text`, `secs` | subtitle (Victor, Imanol or both) and how long it stays |
| `A`, `B` | what Victor and Imanol do: `wave`, `chat`, `passionate`, `raised`, `open`, `rightOpen`, `listen`, `agree`, `shrug`, `idle` |
| `present` | who points at the radio during the line |
| `cam` | camera move: `wide`, `twoShot`, `closeA`, `closeB`, `dial`, `display`, `orbit`, `low` |

Camera moves are slow drifts built from the radio's placement, eased into each
other over 2.4 s with no cuts; depth of field follows the subject. The tour
clock keeps running when you take the camera back, so the presenters keep
talking. `src/components/Narration.tsx` draws the subtitle overlay (speaker in
their colour, a progress bar). There is no voice audio yet.

---

## Making a presenter

All headless; API keys come from the gitignored `.env` (`GEMINI_API_KEY`,
`MESHY_API_KEY`, see `.env.example`). Photos go in `references/`
(`<name>_t_front/side/back.jpg`, `<name>_face_front/side.jpg`); that folder is
git-ignored because it holds team members' photos.

```bash
# 1. clean T-pose + face sheet with Gemini "Nano Banana Pro"
uv run tools/nano_banana.py sheet <name>
# 2. textured 3D model from the front/side/back T-poses (Meshy multi-image-to-3D)
G=labs/3d-viewer/references/generated/<name>
uv run tools/meshy3d.py create $G/<name>_t_front.png $G/<name>_t_side.png $G/<name>_t_back.png \
    --pose t-pose --out labs/3d-model/characters/<name>/<name>_meshy.glb
# 3. normalise (1.83 m, front +Z), slim (SLIM), decimate to 10k triangles, export <name>_tpose.glb
/Applications/Blender.app/Contents/MacOS/Blender -b --factory-startup \
    -P labs/3d-model/characters/rig_meshy_character.py -- <name>
# 4. Meshy rig (Mixamo skeleton) + the 10 talking clips → the viewer model
uv run tools/meshy3d.py animate labs/3d-model/characters/<name>/<name>_tpose.glb \
    --actions 28 56 308 310 313 314 47 25 317 0 --out labs/3d-model/characters/<name>/<name>_explain.glb
cp labs/3d-model/characters/<name>/<name>_explain.glb labs/3d-viewer/public/models/<name>.glb
```

Step 3 also writes a version fitted to the Quaternius mannequin skeleton
(46 clips) to `public/models/<name>.glb`, which step 4's copy replaces.
`uv run tools/meshy3d.py library --search talk` lists other library clips
(free); rigging costs 5 Meshy credits and each clip 3. Then add the model to
`MODELS` and a slot to `PRESENTERS` in `Hologram.tsx`.

**Earlier attempt (kept for reference):** before Meshy, Imanol was built
procedurally by `labs/3d-model/characters/build_imanol.py`. It's a headless
Blender script that lofts a body from silhouette measurements of the Nano
Banana sheet, shapes the head from a displaced sphere and colours
sweater, jeans, hair and beard as material zones, all skinned to the
Quaternius skeleton. It worked, but the result was ~47k triangles and only
loosely resembled him, so we moved to Meshy, which gives a recognisable
likeness and a real texture at 10k triangles. The script now writes to
`labs/3d-model/characters/imanol/imanol_procedural.glb` and is no longer used
by the viewer.

---

## Debug panel

Collapsed under the top bar; open it with the arrow.

![Debug panel](docs/viewer-debug-panel.png)

| Folder | Controls |
|---|---|
| **Presenter · Victor / Imanol** | figure, animation (*Explain (auto)*, *Procedural Idle* or any clip), show, present radio + arm weight, along / across the radio, facing radio ↔ camera |
| **Hologram** | shared look: enabled, colour, model colour mix, intensity, height · *effects*: flicker, glitch, scan speed/density, beam, particles |
| **Studio** | key, reflection card, rim, fill, environment, contact shadow |
| **Radio** | mock generator on/off |
| **Display** | layout, palette, brightness |
| **Keys** | glow colour, idle / selected / pressed glow, transmission (translucency) |

---

## Project structure

```
labs/3d-viewer/
├── index.html · package.json · vite.config.ts · tsconfig.json
├── docs/                      ← screenshots used in this README
├── public/
│   ├── scene/
│   │   ├── nf01_scene.glb           ← NF-01 device + tiled floor (PBR, live parts as separate nodes)
│   │   ├── nf01_studio.hdr          ← studio_small_09 (Poly Haven, 1K) for reflections
│   │   ├── radio_scene.glb · environment.hdr ← previous baked radio scene, no longer loaded
│   │   └── view_transform_lut.*     ← Blender AgX as a 3D LUT
│   ├── models/victor.glb · imanol.glb ← presenters (Meshy, Mixamo rig, 10 talking clips)
│   ├── models/imanol-meshy.glb        ← Imanol's original Meshy download (2 clips)
│   ├── models/mannequin.glb           ← Quaternius mannequin (CC0) + licence, no longer used
│   ├── sounds/                ← hi75-knob, raddy-medium (button-sounds, MIT) + licence
│   ├── fonts/Orbitron.ttf     ← display digits (OFL)
│   └── reference/nf01_*.png   ← Cycles renders for the compare slider (shot_*.png: old scene)
├── src/
│   ├── App.tsx · main.tsx · styles.css
│   ├── sceneData.json/.ts     ← exposure, camera presets, device pose (json written by export_viewer.py)
│   ├── extraShots.ts          ← viewer-only presets (Presenters)
│   ├── tour.ts                ← narration, tour clock, camera moves, presenter spots
│   ├── components/
│   │   ├── Viewer.tsx         ← Canvas, environment, scene, effects
│   │   ├── Radio.tsx          ← GLB, live screen, glass, knobs/buttons/keys, sounds
│   │   ├── Hologram.tsx       ← presenters: models, Explain mode, gesture, shader, projector
│   │   ├── Narration.tsx      ← tour subtitles overlay
│   │   ├── CameraRig.tsx      ← orbit controls, preset moves (Blender lens/FOV), tour camera + clock
│   │   ├── Effects.tsx        ← depth of field, glow, view transform
│   │   └── ViewTransform.ts   ← LUT effect
│   └── radio/
│       ├── store.ts           ← RadioSnapshot (mirrors live.rs), controls, transport, mock generator
│       ├── stations.ts        ← stations + signal formula (mirrors generator.rs)
│       ├── screen.ts          ← display layouts and palettes
│       └── sounds.ts          ← click sounds
└── _bake/
    └── export_scene.py        ← Blender export script (the rest of _bake/ is git-ignored)
```

---

## Regenerating the assets from Blender

Open `../3d-model/nf01/nf01_scene.blend` and run in Blender's Python console:

```python
RENDER_REFS = True   # False skips the five Cycles reference renders (~1 min each)
exec(open("…/labs/3d-model/nf01/export_viewer.py").read())
```

It swaps every material for a glTF-friendly twin (object-level override, so
the Cycles materials stay intact), exports `public/scene/nf01_scene.glb`,
writes `src/sceneData.json` (shots converted to three.js space:
blender x, y, z → three x, z, −y) and renders `public/reference/nf01_*.png`.
Object names the viewer drives: `Radio_LiveScreen`, `Radio_DisplayGlass`,
`Knob0`, `Knob1`, `Key_1…6`, `Led_1…6`, `Room_*` (floor).

## Assets and licences

| Asset | Source | Licence |
|---|---|---|
| Scene textures (oak, plaster, floor, plastic, imperfections), HDRI | Poly Haven, ambientCG (see `../3d-model`) | CC0 |
| Mannequin + animations | [Quaternius · Universal Animation Library](https://opengameart.org/content/universal-animation-library) | CC0 |
| Presenter models + talking animations | Generated for this project with [Meshy](https://www.meshy.ai) (image-to-3D, rigging, animation library) from Gemini reference sheets | Meshy terms of the generating account |
| Click sounds (`hi75-knob`, `raddy-medium`) | [button-sounds](https://buttons.joshwcomeau.com) by Josh Comeau | MIT |
| Orbitron font | Google Fonts | SIL OFL 1.1 |

---

## Known limitations / next steps

- **No bake yet.** Lighting is real time; the Cycles look (wear, dust, rust
  bleed around the screws, anisotropic brushing) is only in the Blender
  renders. A bake onto the `BakeUV` channel that every device mesh already has
  would bring it over.
- **Real-time rig is an approximation** of the Cycles studio: tune it under
  Debug → Studio and compare with the *Compare with Cycles* slider.
- **Tour has no voice yet:** the narration is subtitles only.
- **Engine link is one-way so far:** the viewer can receive snapshots but
  doesn't send control changes back to the generator.
