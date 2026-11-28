# TOPO // HOLO-DECK — Holographic Topographic Terrain Visualizer

> **Date:** 2026-11-28  
> **Stack:** React 18 · TypeScript · Three.js (WebGL) · 2D Projected HUD Canvas · CSS Hardware Skeuomorphism

A pure-web recreation of a physical 4×3 MIDI hardware controller driving a real-time 3D holographic topographic terrain diorama (inspired by `@nubivore`'s reference video). Both the tactile anodized controller deck and the procedural 3D terrain + layered HUD graphics run live in the browser at 60 FPS with zero external 3D model files.

![TOPO // HOLO-DECK Preview](./assets/preview.png)

---

## What We Built

### 1. Procedural 3D Alpine Terrain & Holographic Layer Stack (`TopoScene.tsx`, `terrainGen.ts`)

Instead of static assets, every terrain preset is generated deterministically from seeded multi-octave ridged multifractal + domain-warped fBM noise on a `96×96` heightfield grid.

```
         ┌─────────────────────────────────────────┐   ◀── Projected 2D HUD Canvas
         │  ▲ PEAK 4948m    ◎ E 1575m   ◆ B 1950m  │       (Curved Bezier leaders,
         └──────────────┬──────────────┬───────────┘        collision-free telemetry)
                        │              │
   [DAT]  ┌─────────────┴──────────────┴───────────┐   ◀── Layer 3: 8×8 Scan Matrix
          │  ░░▓▓░░  Diagonal-hatched active cells │       Dynamic 512×512 CanvasTexture
          │  +  ○    Telemetry crosshairs & nodes  │       driven by SCAN threshold
          ├────────────────────────────────────────┤
          │  ⋮       ⋮ (Vertical laser drop-lines) │   ◀── 3D Wireframe Bounding Cage
          │                                        │       (Vertical height = LAYER knob)
   [ISO]  ├────────────────────────────────────────┤   ◀── Layer 2: Topographic Contours
          │   ╭──╮   Real Marching Squares         │       8 elevation bands extracted
          │  ╰────╯  iso-elevation contours        │       from live heightfield
          ├────────────────────────────────────────┤
   [GEO]  │   ▲▲   3D Alpine Diorama + H2O Lakes   │   ◀── Layer 1: Terrain Mesh + Skirt
          │  ████  Stratified cutaway rock walls   │       Biome vertex colors + SUN light
          └────────────────────────────────────────┘
```

#### Key Visual Systems
- **`GEO` Base Diorama**:
  - Biome-shaded alpine terrain (submerged lake bed → pine forest → alpine meadow → granite cliffs on steep slopes → snowcaps on high ridges) with a raised perimeter rim so glacial lakes sit naturally enclosed inside mountain basins.
  - Stratified rust/umber geological cutaway skirt walls around all 4 edges.
  - Translucent turquoise `H2O` water plane that floods or drains valleys smoothly.
  - Surface POI markers (`PEAK`, `A`–`F`) connected by a dotted ground trail.
- **`ISO` Topographic Contour Plane**:
  - Real elevation contour segments extracted via **Marching Squares** (`extractContours()` in `terrainGen.ts`) across 8 normalized elevation thresholds, rendered with additive glowing lines plus a subtle contour echo over the terrain.
- **`DAT` Tactical Scan Grid**:
  - `8×8` grid backed by a dynamic `512×512` `CanvasTexture`. Cells whose average/peak elevation exceeds the `SCAN` threshold light up with diagonal hatching, glowing cell outlines, micro-dot matrices, and pulsing telemetry crosshairs (`+`, `○`).
- **Projected 2D HUD Overlay**:
  - Overlaid 1:1 on top of the WebGL canvas (explicitly locked to `100% × 100%` CSS dimensions for pixel-accurate alignment on 1×, 2× Retina, and 3× displays).
  - Projects 3D world anchors every frame (`Vector3.project(camera)`) to draw crisp monospace `GEO` / `ISO` / `DAT` corner pills, surface POI icon badges, and curved Bezier callouts with an iterative **2D bounding-box collision solver** so labels never overlap.

---

### 2. Tactile 4×3 Hardware Controller (`HardwareController.tsx`, `topo.css`)

A matte-black anodized aluminum MIDI enclosure with corner hex socket screws, hand-lettered white marker labels, and color-coded status LEDs resting on a dark cutting-mat grid.

| Row | Control | Label | Behavior |
| :--- | :--- | :--- | :--- |
| **Knobs** *(drag up/down, scroll, double-click to reset)* | Knob 1 | `SUN` | Orbits directional sunlight azimuth & elevation across ridges |
| | Knob 2 | `LAYER` | Vertically explodes `GEO`, `ISO`, and `DAT` planes + wireframe cage |
| | Knob 3 | `TILT` | Adjusts camera pitch angle (low dramatic angle → steep overhead) |
| | Knob 4 | `SPIN` | Orbits camera yaw (`0°–360°`) around the diorama |
| **Faders** *(drag, click track, scroll, double-click to reset)* | Fader 1 | `GEO RES` | Morphs terrain geometric detail from stepped/faceted low-poly to full alpine resolution |
| | Fader 2 | `SCAN` | Sweeps the elevation threshold that illuminates hatched cells on the `DAT` grid |
| | Fader 3 | `ALTITUDE` | Scales vertical mountain relief, snowline, and live meter readouts (`PEAK 4948m`, etc.) |
| | Fader 4 | `H2O` | Raises or drains the translucent turquoise glacial lakes |
| **Switches** *(backlit mechanical keycaps)* | Key 1 | `BOOTUP` | Toggles holographic HUD layers on/off with smooth animation (`B`) |
| | Key 2 | `ORTHO 1` | Switches to 3D orthographic isometric projection (`1`) |
| | Key 3 | `ORTHO 2` | Switches to top-down orthographic cyan/magenta tactical sonar map with radial callouts (`2`) |
| | Key 4 | `PRESET` | Cycles 4 terrain archetypes & HUD palettes (`P`) |

#### Built-In Presets (`types.ts`)
1. **Thermal Amber** — Orange/amber wireframe & hatch (`caldera` archetype)
2. **Tactical Emerald** — Orange wireframe + emerald green scan matrix & callouts (`massif` archetype)
3. **Arctic Sonar** — Cyan wireframe + violet/magenta hatch accents (`cirque` archetype)
4. **Crimson Recon** — Crimson wireframe + warm gold scan highlights (`crater` archetype)

---

### 3. Rendering & Data Pipeline

```mermaid
flowchart LR
  HC["HardwareController.tsx<br/>(Knobs, Faders, Keycaps)"] -->|TopoState| APP["TopoApp.tsx<br/>(State, Zoom, Shortcuts, Layout)"]
  APP -->|state + zoom| SCENE["TopoScene.tsx"]
  PRESET["types.ts<br/>(4 HUD Presets)"] --> GEN["terrainGen.ts<br/>(Heightfield, 8x8 Stats,<br/>Marching Squares, POIs)"]
  GEN --> SCENE
  SCENE --> WEBGL["Three.js WebGL Canvas<br/>(Terrain, Skirt, H2O, ISO, DAT, Cage)"]
  SCENE --> HUD["2D Projected HUD Canvas<br/>(Collision-Free Callouts, Corner Tags, POIs)"]
  WEBGL -.->|drag orbit / wheel zoom| APP
```

---

### 4. Interactive Viewport & Shortcuts

- **Drag on the 3D scene**: Directly orbits (`SPIN`) and tilts (`TILT`), syncing back to the hardware knobs.
- **Scroll / trackpad pinch**: Smoothly zooms in/out (`45%`–`240%`) in Perspective, `ORTHO 1`, and `ORTHO 2` modes.
- **Top-right controls**: `− / 100% / +` zoom buttons, `Auto-Spin` toggle, and `Split View` / `Stack View` layout switcher (defaults to Split View on screens `>= 960px`, vertical stack on narrow/portrait screens).
- **Keyboard shortcuts**: `B` (Bootup), `1` (Ortho 1), `2` (Ortho 2), `P` (Preset), `Space` (Auto-Spin), `+`/`-`/`0` (Zoom In / Out / Reset).

---

## Directory Structure

```text
labs/visuals/
├── assets/
│   └── preview.png            # 2x Retina desktop screenshot
├── HardwareController.tsx     # 4x3 tactile MIDI controller UI (knobs, faders, keycaps)
├── TopoApp.tsx                # Root state, zoom, auto-spin, keyboard shortcuts, layout
├── TopoScene.tsx              # Three.js WebGL renderer + 2D projected HUD canvas
├── index.html                 # Standalone Vite entry page
├── main.tsx                   # Standalone React mount
├── terrainGen.ts              # Procedural heightfield, Marching Squares contours, POIs
├── topo.css                   # Cutting-mat surface, anodized chassis, LEDs, responsive layout
├── types.ts                   # TopoState, OrthoMode, HUD_PRESETS, ORTHO2_PALETTE
└── README.md                  # This document
```

---

## Running Locally

From the repository root:

```bash
npm install
npm run dev
```

Then open either:
- **Standalone page:** `http://localhost:<port>/labs/visuals/`
- **Inside the main app:** click **Topo HUD** in the top navigation bar (routes to `/labs/visuals`).
