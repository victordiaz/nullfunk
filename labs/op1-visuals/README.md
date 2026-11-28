# OP-F13 — Parametric OP-1-Style Visuals

**Date:** 2026-11-28
**Stack:** F13 Espresso API (SVG drawings) · vanilla JS + SVG · no build step, no dependencies
**Files:** [`objects.html`](objects.html) (v2, rigged objects) · [`index.html`](index.html) (v1, generic effects)

Teenage Engineering OP-1–style visuals made from F13 drawings. F13 draws an object (spring, tape reels,
VU meter…) and names every part in the SVG. We use those names to **rig each object with its own
parameters**: spring length and number of coils, how much tape is on each reel, the VU needle level, petal bloom,
rocket thrust and so on. Four OP-1 coloured encoders control them live.

![v2 device](assets/v2_device.png)

---

## Contents

- [How it works](#how-it-works)
- [What we did (timeline)](#what-we-did-timeline)
- [The 8 rigged objects](#the-8-rigged-objects)
- [Shared controls](#shared-controls)
- [v1: generic effects](#v1-generic-effects)
- [How to run / rebuild](#how-to-run--rebuild)
- [Adding a new object](#adding-a-new-object)
- [Known issues and ideas](#known-issues-and-ideas)

---

## How it works

```mermaid
flowchart LR
  P["gen.py<br/>12 prompts:<br/>'a coiled metal spring, minimal flat line drawing'"] --> F13["F13 Espresso API"]
  F13 --> S["svg/*.svg<br/>&lt;g data-component-id&gt;&lt;!--coil--&gt;…"]
  S --> B["build2.py<br/>inlines SVGs + rigs.js<br/>into template2.html"]
  B --> H["objects.html<br/>(single file)"]
  H --> R["Browser: parse parts by label → getBBox()<br/>→ rig.setup() → rig.frame() at 60 fps"]
```

Every F13 component looks like this:

```xml
<g id="component-6" data-component-id="6">
  <g fill="#000000" stroke="none"><!--needle--><path d="M440.8 403.9 L427.5 404.5 …" fill="#343435"/></g>
</g>
```

At load time the page wraps each component in its own `<g>`, reads its label from the comment and
measures its bounding box. Each **rig** in [`rigs.js`](rigs.js) then:

- **`setup(ctx)`** finds parts by label (`ctx.by("coil")`), works out pivots and centres (reel hubs, needle pivot, flower centre), and clones template parts when it needs more of them (coils, balls, moons).
- **`frame(ctx, state, knobs, t, dt)`** sets each part's `transform` from the 4 knob values. It can also call `ctx.fitX/fitY` so long objects (a stretched spring, a rocket in flight) stay on screen.

Colours come from a palette per role. Each rig maps labels to roles 0–4 (blue, green, white, orange,
grey on OP-1), so recolouring never touches the geometry.

---

## What we did (timeline)

1. **Generated 12 drawings** with [`gen.py`](gen.py): tape, tombola, VU, spring, cow, rocket, robot, speaker, keyboard, planet, radio and flower, each with the style suffix *"minimal flat line drawing, simple geometric shapes, few parts"* (0.8–16 s each).
2. **v1 ([`index.html`](index.html)):** generic per-part effects (explode, spin, wobble, hue, kaleidoscope copies). It was fun, but every object behaved the same.
3. **Looked inside the SVGs:** every component carries a semantic label (`coil`, `hook`, `rim`, `magnetic tape`, `needle`, `bouncing ball`, `petal`, `fuselage`, `moon`, `speaker cone`, `sound wave`…).
4. **v2 ([`objects.html`](objects.html)):** chose the 8 drawings whose labels allow meaningful rigs and wrote one rig per object in [`rigs.js`](rigs.js), with a cleaner OP-1 device UI, palettes, line modes and an LFO.

---

## The 8 rigged objects

Each object has 4 parameters, mapped to the OP-1's blue, green, white and orange encoders.

| Object | Blue | Green | White | Orange | Rig trick |
|---|---|---|---|---|---|
| Spring | length | coils (4–48) | girth | bounce | one `coil` is cloned N times along the axis; the bottom `hook` follows the last coil |
| Tape | reel speed | balance | gap | reel size | `magnetic tape` parts scale per reel; the emptier reel spins faster (angular speed ∝ 1/radius) |
| VU | level | signal | damping | glow | `needle` rotates around its pivot with meter ballistics; the peak LED (`button`) lights above 85% |
| Tombola | balls (1–40) | spin | gravity | size | `bouncing ball` cloned; ball physics with wall and ball-to-ball collisions inside the spinning `inner wall` |
| Flower | bloom | petal length | pistil | sway | each `petal` (and its tips and stripes) rotates around the `sepal` centre in proportion to its angle |
| Rocket | length | fins | thrust | lift | `fuselage` stretches from its base, the `nose cone` rides on top, and a procedural flame flickers below |
| Planet | ring tilt | ring size | moons (0–14) | orbit | rings scale on Y for tilt; cloned `moon`s orbit and move behind the planet on the far side |
| Speaker | pump | tempo (bpm) | wave spread | size | `speaker cone` and `dust cap` pump on each beat; `sound wave`s travel outward and fade |

| | | | |
|---|---|---|---|
| ![](assets/obj_spring.png) | ![](assets/obj_tape.png) | ![](assets/obj_vu.png) | ![](assets/obj_tombola.png) |
| ![](assets/obj_flower.png) | ![](assets/obj_rocket.png) | ![](assets/obj_planet.png) | ![](assets/obj_speaker.png) |

---

## Shared controls

| Control | What it does |
|---|---|
| fill / line / dual | flat fills, coloured outlines only, or dark fill with coloured outlines |
| palette (`p`) | `op-1`, `f13` (original colours), `mono`, `field`, `pastel`, `heat` |
| tempo · zoom · stroke · grid | global time scale, zoom, outline width, background grid |
| lfo · lfo depth · lfo rate | slowly moves all 4 knobs on its own (the knob indicators move too) |
| rand (`r`) · reset · play (`space`) | randomise knobs, palette and style; reset; pause |
| svg ↓ | download the current frame as an SVG |
| keys `1`–`8` | switch object; double-click a knob to reset it |

![Spring, line mode, mono palette](assets/obj_spring_line_mono.png)

---

## v1: generic effects

[`index.html`](index.html) is the first version: all 12 drawings, with explode, spin, wobble and hue on the
encoders, and speed, scale, kaleidoscope copies, width, density, trail and palette on sliders.

![v1](assets/v1_effects.png)

---

## How to run / rebuild

```bash
open labs/op1-visuals/objects.html          # just open it; it is a single self-contained file

# regenerate drawings (needs F13_API_KEY in the environment)
cd labs/op1-visuals && python3 gen.py
# rebuild pages after editing template2.html / rigs.js
python3 build2.py      # → objects.html
python3 build.py       # → index.html (v1)
```

## Adding a new object

1. Add a prompt to `JOBS` in [`gen.py`](gen.py) and run it.
2. List its labels: `grep -o '<!--[^>]*-->' svg/<name>.svg | sort | uniq -c`.
3. Add a rig to `RIGS` in [`rigs.js`](rigs.js) with `name`, 4 `knobs`, a `roles` map (label → colour role), `setup` and `frame`.
4. Add the name to `order` in [`build2.py`](build2.py) and rebuild.

## Known issues and ideas

- **F13 output varies:** a new generation can return different labels or part counts, so the rigs look parts up by label and fall back to colour role 2 for unknown parts.
- **Spring hooks:** at extreme lengths the hooks can overlap the first and last coils slightly.
- **Planet occlusion:** the planet and ring are drawn as fixed layers by F13, so a strong ring tilt shows the original cut-out.
- **Next:** drive the knobs from the NF-01 radio engine (BPM → speaker tempo, energy → VU level, `tape_wear` → tape balance) or from MIDI CC.
