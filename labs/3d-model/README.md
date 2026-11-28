# 3D Model — "FM 98.5" Radio

**Date:** 2026-11-28
**Tool:** Blender 5.2.0 LTS (Cycles), driven through the MCP for Blender add-on (v2.0)
**File:** [`radio_scene.blend`](radio_scene.blend)

A recreation in Blender of a concept portable FM radio: a black textured
housing, a large glowing green "FM 98.5" display, knurled knobs and transport
buttons. It sits on a light oak table by a bright window, as in the
reference images. The telescopic antenna was left out on purpose.

![Hero render](renders/shot_hero.png)

---

## Contents

- [Reference](#reference)
- [Folder layout](#folder-layout)
- [What we did (timeline)](#what-we-did-timeline)
- [Scene structure](#scene-structure)
- [The device](#the-device)
- [Materials](#materials)
- [Lighting and render settings](#lighting-and-render-settings)
- [Shots](#shots)
- [How to re-render](#how-to-re-render)
- [Asset sources and licences](#asset-sources-and-licences)
- [Known differences and ideas](#known-differences-and-ideas)

---

## Reference

The model was built from two reference images:

| Scene | Orthographic views |
|---|---|
| ![Scene reference](reference/scene_reference.jpg) | ![Device views reference](reference/device_views_reference.jpg) |

The scene image set the mood, camera angle and setting. The FRONT / TOP / BACK /
SIDE sheet set the proportions and the positions of every control.

---

## Folder layout

```
labs/3d-model/
├── README.md               ← this file
├── radio_scene.blend       ← the scene (all paths relative, except one macOS system font)
├── reference/              ← the two reference images
├── renders/                ← final renders (1200 × 896 PNG)
│   ├── radio_scene.png     ← latest hero render
│   └── shot_*.png          ← the six camera shots
├── textures/               ← Poly Haven + ambientCG maps, HDRI (~49 MB, only the maps the scene uses)
└── fonts/
    └── Orbitron.ttf        ← display font for the frequency digits
```

---

## What we did (timeline)

All work was done on **2026-11-28**.

```mermaid
flowchart TD
    A[Update the Blender MCP add-on<br/>protocol 4 → 16] --> B[Download textures<br/>Poly Haven + ambientCG]
    B --> C[Build the room<br/>table, wall, window, floor]
    C --> D[Set up lights, HDRI, camera]
    D --> E[Model the housing<br/>body, front panel, top rim, feet]
    E --> F[Build the display<br/>Orbitron digits + UI]
    F --> G[Model the controls<br/>knobs, grille, buttons, sliders]
    G --> H[Match the reference framing<br/>rotate device, tune camera]
    H --> I[First full render]
    I --> J[Sharper focus<br/>f/2.2 → f/5.6]
    J --> K[Add surface imperfections<br/>fingerprints, smears, dust, edge wear]
    K --> L[Make imperfections stronger<br/>so they show from the camera]
    L --> M[Six camera shots<br/>with the device repositioned for each]
    M --> N[Move everything to labs/3d-model]
```

1. **Add-on update.** The MCP add-on in Blender was out of date (protocol 4,
   while the server expects 16). We updated it with `uvx mcp-for-blender install-addon`
   and reloaded it in Blender.
2. **Textures.** Downloaded 2K maps straight from the Poly Haven and ambientCG
   public APIs. The add-on's own Poly Haven integration was switched off.
3. **Room.** Built an oak table (top, four legs and aprons), a thick plaster
   wall with a window opening, a deep white window seat, a window frame with
   glass, a bright exterior plane and a wooden floor.
4. **Lighting and camera.** An area light fills the window, a soft sun adds
   warmth, and an interior HDRI supplies the ambient light. The camera tracks
   an aim point, with depth of field.
5. **Housing.** Modelled at real size from the orthographic sheet (see
   [The device](#the-device)).
6. **Display.** Text objects and emissive geometry. "98.5" uses Orbitron,
   stretched vertically to match the tall digits in the reference.
7. **Controls.** Procedural knurled knobs (bmesh), a speaker grille of 440
   holes on a hexagonal grid, record/play/stop buttons, six slider switches,
   and the +/− buttons.
8. **Matching the reference.** The device was rotated 50° on the table and
   the camera moved until the framing matched the reference. We fixed
   three problems along the way:
   - The digits were too wide.
   - The emission was so strong it clipped to white.
   - The raised front panel hid the screen at a low angle, so the display was raised to sit almost flush.
9. **Focus.** The first render was too soft. We moved from f/2.2 to f/5.6 and
   put the focus point at the centre of the device.
10. **Imperfections.** The plastic looked too clean, like CG. We added a shared
    `Imperfections` shader node group, fed by real ambientCG scans. It was
    tuned twice: the first pass looked grimy, the second could barely be seen.
11. **More shots.** We added five more cameras. Each one stores its own
    device position, which is applied before rendering.
12. **Organisation.** Everything moved from `blender/` to `labs/3d-model/`.

---

## Scene structure

```mermaid
graph TD
    Scene --> Room[Collection: Room]
    Scene --> Radio[Collection: Radio]

    Room --> Table[TableTop + 4 legs + 4 aprons]
    Room --> Wall[WallLeft / WallRight / WallBelow / WallAbove]
    Room --> Win[Window frame + Glass + WindowSeat]
    Room --> Out[Outside — emissive plane]
    Room --> Floor
    Room --> Lights[WindowLight · Sun]
    Room --> Cams[Camera + Cam_hero … Cam_backlit<br/>each with _aim and _focus empties]

    Radio --> Empty((Radio empty<br/>parent of every part))
    Empty --> Body
    Empty --> FrontPanel
    Empty --> TopRim
    Empty --> Feet[Foot0–3]
    Empty --> Display[Screen + text + UI widgets]
    Empty --> Knobs[Knob0–5<br/>body · cap · mark · skirt · ticks]
    Empty --> Grille
    Empty --> Buttons[BtnPanel · Rec/Play/Stop · Sliders · +/−]
```

The whole device hangs off one empty called **`Radio`**. To move or rotate
the radio, change only that object.

World coordinates: the table top is at **z = 0.75 m**, and the table runs
x −0.30 → 1.00 and y −0.25 → 0.55. The wall starts at y = 0.62, and the
window opening is at x −1.55 → −0.45.

---

## The device

Dimensions were taken from the FRONT/SIDE sheet. The sheet's scale is
0.473 mm per pixel, with the device width fixed at 22 cm.

```
                         220 mm
 ┌──────────────────────────────────────────────────────────┐ ─┐
 │▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓ TopRim ▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓│  │
 │ F ██  ███  █   ███    RADIO-ACTIVE        ▁▂▃▄▅▆▇█  4.8V │  │
 │   █ █ █ █  █   █      FM TUNING      ◯   ▮       ▪      │  │ display
 │ M ██  ███  █   ███    ~~~~~~~~~~~~        ▮  -0.5  +5    │  │ ≈ 55 mm
 │      █ █ █    █  ▪   ⌇⌇⌇⌇⌇⌇⌇                             │  │
 ├──────────────────────────────────────────────────────────┤  │ 118 mm
 │     ⠿⠿⠿⠿⠿⠿⠿             Tuner  Band  Sweep  Volume       │  │
 │   ⠿⠿⠿⠿⠿⠿⠿⠿⠿⠿           (◎)   (◎)   (◎)   (◎)          │  │ front
 │   ⠿⠿ grille ⠿⠿                              (+)          │  │ panel
 │   ⠿⠿⠿⠿⠿⠿⠿⠿⠿⠿           (◎)   (◎)  [● ▶ ■]  (−)          │  │ ≈ 63 mm
 │     ⠿⠿⠿⠿⠿⠿⠿           Gain   Bal  [▮▮▮▮▮▮]               │  │
 └──────────────────────────────────────────────────────────┘ ─┘
                     depth (thickness) 43 mm
```

| Part | Size / detail |
|---|---|
| Body | 220 × 118 mm footprint, 2.8 mm bevel, 4 rubber feet |
| Front panel | raised 43 mm high, 2.2 mm bevel; carries the grille and controls |
| Display | 217 × 47 mm, set about 0.5 mm below the front panel |
| "98.5" digits | 95 × 36.5 mm, Orbitron stretched vertically |
| Knobs | Ø 17 mm × 11.5 mm, 36-tooth knurling, domed cap, white indicator line, skirt with 11 tick marks |
| Speaker grille | Ø 51 mm, 440 holes of Ø 1.44 mm, 2.25 mm hexagonal pitch |
| Transport | record (red ring), play (green triangle), stop (square) + 6 slider switches |

---

## Materials

| Material | Source | Notes |
|---|---|---|
| `Oak` | Poly Haven `oak_veneer_01` | box-projected, grain along the table length, brightened and desaturated toward pale natural oak |
| `Plaster` | Poly Haven `white_plaster_02` | brightened to read as a white wall |
| `Floor` | Poly Haven `wood_floor` | |
| `RadioPlastic` | ambientCG `Plastic012A` | darkened, roughness remapped to 0.55–0.80 for a matte powder-coat finish, plus imperfections |
| `KnobRubber` | procedural | plus imperfections |
| `ScreenBlack` | procedural | dark glass, low specular, plus imperfections (smudges) |
| `LCD_*` | emission | green digits, white/grey UI text, orange/blue/yellow waveforms |
| World | Poly Haven `lebombo` HDRI | strength 0.4, ambient fill only |

### The `Imperfections` node group

One shader node group adds wear to the housing, knobs and screen. It sits
between a material's own colour, roughness and normal inputs and its
Principled BSDF:

```mermaid
flowchart LR
    subgraph Inputs
        C[Color]
        R[Roughness]
        N[Normal]
    end
    FP[Fingerprints002<br/>roughness scan] -->|threshold 0.30–0.70| RM
    SM[Smear004<br/>roughness scan] -->|streak variation| RM
    DU[SurfaceImperfections015<br/>opacity scan] -->|threshold 0.64–0.85| DM[dust mask]
    BV[Bevel normal · true normal] -->|1 − dot| EM[edge mask]
    NZ[Noise] -->|break up repetition| RM
    R --> RM[roughness mix]
    DM --> RM
    EM --> RM
    C --> CM[colour mix]
    DM -->|grey specks| CM
    EM -->|slight lift| CM
    N --> BU[bump from prints]
    FP --> BU
    RM --> RO[Roughness out]
    CM --> CO[Color out]
    BU --> NO[Normal out]
```

- **Fingerprints** lower the roughness: oily prints look glossier on matte
  plastic. On the glossy screen the value is negative, so prints make it
  *duller* there.
- **Smears** add gentle streaks of shinier and duller surface.
- **Dust** adds sparse light-grey specks, which also raise the roughness.
- **Edge wear** finds convex edges by comparing the bevel normal with the
  true normal, then makes them slightly polished and lighter.
- All textures are mapped in the coordinate space of the `Radio` empty, so
  the pattern stays put when the device moves.

Strength per material, editable on the group node inside each material:

| Material | Fingerprints | Smears | Dust | Edge Wear |
|---|---|---|---|---|
| RadioPlastic | 0.40 | 0.16 | 0.55 | 1.0 |
| KnobRubber | 0.40 | 0.10 | 0.40 | 1.2 |
| ScreenBlack | −0.35 | 0.12 | 0.25 | 0.0 |

---

## Lighting and render settings

| Setting | Value |
|---|---|
| Engine | Cycles, GPU (Metal) |
| Samples | 200, adaptive, denoised |
| Resolution | 1200 × 896 |
| View transform | AgX, exposure +0.5 |
| Window light | area light, 1.1 × 1.5 m, 900 W, slightly warm white |
| Sun | 2.0 strength, 12° angle, warm |
| Exterior | emissive plane behind the window (strength 6, casts no shadow) |

One shot takes about 70–90 s on this machine.

---

## Shots

Each camera `Cam_<name>` stores the device position for its shot in a
custom property, `radio_pose`.

| Shot | Device | Camera | Render |
|---|---|---|---|
| **hero** | flat, rotated 50° | ¾ from front-right, 76 mm, f/5.6 | ![](renders/shot_hero.png) |
| **topdown** | flat, rotated −12° | straight down, 62 mm, f/8 | ![](renders/shot_topdown.png) |
| **lowangle** | flat, rotated −12° | near table height, 80 mm, f/2.8 | ![](renders/shot_lowangle.png) |
| **upright** | standing on its bottom edge, rotated −28°, against the wall | front, slightly above, 70 mm, f/4 | ![](renders/shot_upright.png) |
| **detail** | flat, rotated 50° | macro on the knobs, 100 mm, f/4 | ![](renders/shot_detail.png) |
| **backlit** | flat, rotated 78° | low, looking into the window, 68 mm, f/2.8 | ![](renders/shot_backlit.png) |

---

## How to re-render

The `.blend` contains a text block called `shots`, which defines
`use_shot(name, filepath)`. Open the **Scripting** workspace and run:

```python
import bpy
exec(bpy.data.texts["shots"].as_string())

use_shot("detail", "//renders/shot_detail.png")   # positions the radio + sets the camera
bpy.ops.render.render(write_still=True)
```

To render everything:

```python
for name in ["hero", "topdown", "lowangle", "upright", "detail", "backlit"]:
    use_shot(name, f"//renders/shot_{name}.png")
    bpy.ops.render.render(write_still=True)
```

There is also a text block called `helpers`, with the functions used to
build the scene: `box`, `pbr_mat`, `simple_mat` and others.

---

## Asset sources and licences

| Asset | Source | Licence |
|---|---|---|
| oak_veneer_01, white_plaster_02, wood_floor, lebombo HDRI | [Poly Haven](https://polyhaven.com) | CC0 |
| Plastic012A, Fingerprints002, Smear004, SurfaceImperfections015 | [ambientCG](https://ambientcg.com) | CC0 |
| Orbitron font | [Google Fonts](https://fonts.google.com/specimen/Orbitron) | SIL Open Font License 1.1 |
| DIN Alternate Bold (small UI labels) | macOS system font | not shipped here; loaded from `/System/Library/Fonts/Supplemental/` |

The DIN font is the only absolute path in the file. On a machine without it,
Blender falls back to its built-in font for the small labels.

---

## Update: changes for the 3D viewer (2026-11-28)

The model was adapted for the interactive web viewer in
[`../3d-viewer`](../3d-viewer), which draws the screen live and animates the
controls:

- **Display:** the static LCD geometry ("FM 98.5", "FM TUNING", bars,
  waveform) was removed. The screen is now blank black, and the viewer
  draws it live from the radio generator's state.
- **Glass:** a glass cover (`DisplayGlass`, IOR 1.5, roughness 0.03) now
  sits over the display.
- **Transport:** the tiny record/play/stop buttons and the six slider
  switches were replaced by three larger rubber keys (`Key_Rec`,
  `Key_Play`, `Key_Stop`, 9 × 20 mm) with a red dot, green triangle and
  white square.

The renders in `renders/` predate these changes and still show the old
display and buttons.

---

## Known differences and ideas

- **Display green** is paler and more mint than in the reference, because AgX
  desaturates bright emission. The *Standard* view transform or a
  compositor glare would give a more saturated glow.
- **Front-panel seam:** the joint between the raised front panel and the
  body shows as a groove in side-on shots (`lowangle`, `backlit`).
- **Dust** reads strongly in the close shots (`detail`). Lower `Dust` on the
  `RadioPlastic` and `KnobRubber` group nodes if needed.
- **Not modelled:** the antenna (on purpose), the back battery door, the
  screws, and the back label ("AMP UP / LFO").
- **Textures** were trimmed to the 16 maps the scene actually loads (~49 MB).
  The unused maps (NormalDX, displacement, the colour and normal maps of the
  imperfection scans) were deleted. They can be downloaded again from
  ambientCG if needed.
