# 3D Viewer: NF-01 Radio

**Date:** 2026-11-28
**Stack:** Vite 8 · React 19 · TypeScript · three.js 0.187 via React Three Fiber 9 (drei, postprocessing) · leva
**Source scene:** [`../3d-model`](../3d-model) (Blender 5.2, Cycles)

An interactive web viewer of the NF-01 radio scene. Its lighting comes from
the Cycles renders, its screen is drawn live from the radio generator's
state, and its controls work: the knobs turn, the buttons press and click.
A small holographic presenter stands next to the device.

![Hero view](docs/viewer-hero.png)

| Presenter | Detail (recording) |
|---|---|
| ![Presenter](docs/viewer-presenter.png) | ![Detail with REC on](docs/viewer-detail-rec.png) |

---

## Contents

- [Run it](#run-it)
- [What you can do](#what-you-can-do)
- [How it matches the Cycles renders](#how-it-matches-the-cycles-renders)
- [The live screen](#the-live-screen)
- [Connecting the real radio generator](#connecting-the-real-radio-generator)
- [Holographic presenter](#holographic-presenter)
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
| **Camera presets** (top bar) | Hero, Detail, Top down, Low angle and Backlit come from the Blender cameras; Presenter frames the hologram. The camera glides between them. |
| Drag / scroll / right-drag on empty space | Orbit, zoom, pan |
| **Knobs** | Drag (up or right turns clockwise; hold Shift for fine control) or scroll over a knob. Detent clicks. |
| **+ / −** | Seek to the next / previous station |
| **Rec** | Toggles recording: the red key glows and the screen shows **● REC** |
| **Play / Stop** | Runs or freezes the generator; the screen shows **■ STOP** when stopped |
| Depth of field / Display glow | Bottom bar toggles |
| **Compare with Cycles** | Fades the matching Cycles render over the live view (same framing) |

The knobs map to the device's printed labels:

| Knob | Label | Drives |
|---|---|---|
| 0 | Tuner | `frequency_mhz` (87.5–108.0, 0.1 MHz detents) |
| 1 | Band | Screen page in the Classic layout: STATION / SCOPE / MIX (3 positions) |
| 2 | Sweep | `energy` |
| 3 | Volume | Volume (meters, ticker) |
| 4 | Gain Lvl | Scope and meter gain |
| 5 | Balance | L/R balance |

---

## How it matches the Cycles renders

Instead of approximating the lighting with real-time lights, it is **baked in Cycles**.

```mermaid
flowchart LR
    subgraph Blender["Blender (_bake/bake_scene.blend)"]
        A[Scene meshes merged<br/>per material] --> B[Bake UVs]
        B --> C[Cycles bake:<br/>diffuse light + colour<br/>direct + indirect]
        B --> D[Roughness and<br/>normal maps]
        E[Cycles 360° HDR probe<br/>from the radio, radio hidden]
        F[AgX view transform<br/>pushed through a lattice]
    end
    C -->|8-bit sRGB + per-map strength| G[GLB<br/>black base colour,<br/>baked light as emissive]
    D --> G
    E --> H[environment.hdr]
    F --> I[view_transform_lut.bin]
    subgraph Viewer["three.js"]
        G --> J[Diffuse light exactly as Cycles]
        H --> K[Reflections through live<br/>roughness / normal maps]
        J --> L[Depth of field · glow]
        K --> L
        L --> M[Blender AgX LUT]
        I --> M
    end
```

- **Diffuse light.** Each surface is exported with a black base colour and
  its baked Cycles lighting as an emissive texture. The soft window light,
  the contact shadows and the light bouncing off the table and walls appear
  exactly as Cycles computed them. Each map is stored as 8-bit sRGB with its
  own scale, which is restored through `KHR_materials_emissive_strength`.
- **Reflections.** Reflections come from a 360° HDR panorama rendered with
  Cycles from the radio's position. They go through the surfaces' real
  roughness and normal maps, so fingerprints and smears still catch the
  window as you orbit.
- **Colour.** Blender's **AgX** view transform is exported as a 33³ LUT.
  Blender itself produces it, by running a grid of HDR values through its
  colour management. A small postprocessing effect applies it, and it
  matches Blender's output numerically. Blender's +0.5 EV exposure becomes a
  linear ×√2 on all light.
- **Camera.** Focal length, sensor width, f-stop and focus come from the
  Blender cameras. The stage keeps the render's 1200 × 896 aspect, so the
  compare overlay lines up.

The small un-baked parts (labels, keys, knobs, the glass) are standard PBR
materials, lit by the same probe.

---

## The live screen

The display is a 2048 × 448 canvas, mapped 1:1 onto the 217 × 47 mm screen
under a real-time glass cover. It is redrawn every frame from the radio
store. **Six layouts × six palettes** are available as design explorations
(Debug → Display):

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

## Holographic presenter

An 18 cm figure on a projector puck at the knob end of the radio, presenting
it.

- **Model:** Quaternius *Universal Animation Library* mannequin (CC0), 46
  animations; it plays `Idle_Talking_Loop`.
- **Gesture:** after each animation frame, the arm nearest the radio is
  aimed at a point above the device, blended with the idle. It points
  correctly wherever the figure stands.
- **Look:** a custom shader that works with the rig's skinning, with an edge
  glow (fresnel), world-height scanlines, a sweeping band, flicker, glitch
  slices and a fade at the feet; drawn additively. The puck has a glowing
  ring, a light pool on the table, a beam (which fades near the camera so
  close-ups stay clean) and rising particles.

---

## Debug panel

Collapsed under the top bar; open it with the arrow.

![Debug panel](docs/viewer-debug-panel.png)

| Folder | Controls |
|---|---|
| **Hologram** | enabled, colour, intensity, height, animation (any of the 46 clips), present radio + arm weight · *effects*: flicker, glitch, scan speed/density, beam, particles · *placement*: along / across the radio, facing radio ↔ camera |
| **Radio** | mock generator on/off |
| **Display** | layout, palette, brightness |

---

## Project structure

```
labs/3d-viewer/
├── index.html · package.json · vite.config.ts · tsconfig.json
├── docs/                      ← screenshots used in this README
├── public/
│   ├── scene/
│   │   ├── radio_scene.glb          ← exported scene (baked light, live parts as separate nodes)
│   │   ├── environment.hdr          ← Cycles 360° probe for reflections
│   │   └── view_transform_lut.*     ← Blender AgX as a 3D LUT
│   ├── models/mannequin.glb   ← hologram figure (CC0) + licence
│   ├── sounds/                ← hi75-knob, raddy-medium (button-sounds, MIT) + licence
│   ├── fonts/Orbitron.ttf     ← display digits (OFL)
│   └── reference/shot_*.png   ← Cycles renders for the compare slider
├── src/
│   ├── App.tsx · main.tsx · styles.css
│   ├── sceneData.json/.ts     ← exposure, camera presets, radio pose (written by the export script)
│   ├── extraShots.ts          ← viewer-only presets (Presenter)
│   ├── components/
│   │   ├── Viewer.tsx         ← Canvas, environment, scene, effects
│   │   ├── Radio.tsx          ← GLB, live screen, glass, knobs/buttons/keys, sounds
│   │   ├── Hologram.tsx       ← presenter figure, shader, projector
│   │   ├── CameraRig.tsx      ← orbit controls + preset moves (Blender lens/FOV)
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

The working scene `_bake/bake_scene.blend` (81 MB, not committed) is
derived from `../3d-model/radio_scene.blend`. In it:

- The meshes are merged per material into an `Export` collection, with
  `bake` UVs.
- The knobs, ±, Rec/Play/Stop keys, the `Radio_LiveScreen` surface and the
  `Radio_DisplayGlass` cover are separate objects, so the viewer can drive
  them by name.

Bake maps go to `_bake/maps/` as EXR/PNG.

```mermaid
flowchart TD
    A[bake_scene.blend] --> B["bake_obj(name, kind, size, samples)<br/>(text block 'bake')<br/>lit · rough · normal"]
    B --> C[_bake/maps/*.exr, *.png]
    C --> D["export_scene.py<br/>build_materials() · export_glb()"]
    A --> E["capture_probe()<br/>→ public/scene/environment.hdr"]
    A --> F["write_presets()<br/>→ src/sceneData.json + reference renders"]
    D --> G[public/scene/radio_scene.glb]
```

In Blender's Python console, with `bake_scene.blend` open:

```python
exec(open("…/labs/3d-viewer/_bake/export_scene.py").read())
build_materials(); export_glb()            # don't save the .blend afterwards: it swaps in export materials
capture_probe(ROOT + "public/scene/environment.hdr")
write_presets()
```

Timing on this machine: a 4096 px lighting bake takes about 25 min, and a
2048 px one about 2–4 min.

---

## Assets and licences

| Asset | Source | Licence |
|---|---|---|
| Scene textures (oak, plaster, floor, plastic, imperfections), HDRI | Poly Haven, ambientCG (see `../3d-model`) | CC0 |
| Mannequin + animations | [Quaternius · Universal Animation Library](https://opengameart.org/content/universal-animation-library) | CC0 |
| Click sounds (`hi75-knob`, `raddy-medium`) | [button-sounds](https://buttons.joshwcomeau.com) by Josh Comeau | MIT |
| Orbitron font | Google Fonts | SIL OFL 1.1 |

---

## Known limitations / next steps

- **Room bakes are quick stand-ins.** The table legs, walls, window and floor
  were baked at 1024 px / 64 samples, so they look grainy. The full-quality
  pass (2048 px, ~20 min) is still to do.
- **Table grain offset.** The merged table-top mesh changed the
  box-projection origin, so the oak grain is shifted slightly from the Cycles
  render. A table-top re-bake with the original origin fixes it.
- **Housing bake leftovers.** The housing's baked light still has faint
  traces of the removed LCD glow and the old button panel, mostly hidden by
  the new keys. A housing re-bake (~25 min) removes them.
- **Hologram framing.** At its current spot the figure is outside the Hero
  and Top down framings (those match the Cycles shots); use Presenter or
  orbit.
- **Engine link is one-way so far:** the viewer can receive snapshots but
  doesn't send control changes back to the generator.
