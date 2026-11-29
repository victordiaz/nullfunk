<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/nullfunk-wordmark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="assets/nullfunk-wordmark-light.svg" />
  <img src="assets/nullfunk-wordmark.svg" alt="NULLFUNK NF-01" width="220" />
</picture>

<p>
  <strong><em>"The airwaves are dead. The radio plays on."</em></strong><br />
  A 100% offline radio-synth that composes endless music in pure safe Rust,<br />
  steered in real time by a distilled small language model, on <strong>Web</strong>, <strong>Desktop</strong> and <strong>Android</strong>.
</p>

<p>
  <a href="https://nullfunk.pixeletes.com"><strong>▶ Live 3D studio</strong></a> &nbsp;·&nbsp;
  <a href="https://www.loom.com/share/e87fbd0a271948d79fec520a4c91cf58"><strong>2-minute demo film</strong></a> &nbsp;·&nbsp;
  <a href="https://huggingface.co/imanolgo/nullfunk-dj-v3-qwen3-0.6b"><strong>Model on Hugging Face</strong></a>
</p>

<p>
  <a href="https://nullfunk.pixeletes.com"><img src="https://img.shields.io/badge/Live_Demo-nullfunk.pixeletes.com-f2efe9?style=for-the-badge&labelColor=08090a" alt="Live demo" /></a>
  <a href="https://huggingface.co/imanolgo/nullfunk-dj-v3-qwen3-0.6b"><img src="https://img.shields.io/badge/Hugging_Face-v3_ONNX_+_GGUF-ffd21e?style=for-the-badge&logo=huggingface&logoColor=000" alt="Hugging Face model" /></a>
  <img src="https://img.shields.io/badge/Rust-forbid(unsafe__code)-dea584?style=for-the-badge&logo=rust&logoColor=000" alt="Pure safe Rust" />
  <img src="https://img.shields.io/badge/Offline-100%25_airplane_mode-22c55e?style=for-the-badge" alt="100% offline" />
</p>

<p>
  <strong>Team <code>techno-oligarchs</code></strong> · <a href="https://github.com/victordiaz">Victor Diaz</a> &amp; <a href="https://github.com/ImanolGo">Imanol Gomez</a> · BIG BERLIN HACK 2026<br />
  <strong>Main track:</strong> Distil Labs — <em>Going Offline</em> &nbsp;·&nbsp; <strong>Side challenges:</strong> Gemini · Tavily · Aikido
</p>

<br />

<a href="https://nullfunk.pixeletes.com">
  <img src="assets/screenshots/web-film-hero.png" alt="NF-01 in the 3D web studio, with Victor and Imanol as holographic presenters" width="100%" />
</a>

<sub>The NF-01 in the 3D web studio: a live Rust synth drives the screen, and Victor and Imanol present it as holograms.</sub>

<br /><br />

<table>
  <tr>
    <td align="center" width="25%">
      <h3><code>378 MB</code></h3>
      <sub><strong>Distilled DJ model</strong><br />Qwen3-0.6B v3, Q4_K_M GGUF</sub>
    </td>
    <td align="center" width="25%">
      <h3><code>2.80 s</code></h3>
      <sub><strong>Laptop CPU, p50</strong><br />&lt;1.0 s on GPU · 0 ms fallback</sub>
    </td>
    <td align="center" width="25%">
      <h3><code>28</code> genres</h3>
      <sub><strong>Endless procedural audio</strong><br />SoundFont2 + virtual analog + modal scales</sub>
    </td>
    <td align="center" width="25%">
      <h3><code>0</code> <code>unsafe</code></h3>
      <sub><strong>Pure safe Rust core</strong><br /><code>#![forbid(unsafe_code)]</code></sub>
    </td>
  </tr>
</table>

</div>

---

## Outline

1. [Why NF-01](#why-nf-01)
2. [Showcase](#showcase)
3. [Hardware design](#hardware-design)
4. [Posters](#posters)
5. [Quickstart](#quickstart)
6. [Architecture](#architecture)
7. [Offline model benchmarks](#offline-model-benchmarks)
8. [Security (Aikido)](#security-aikido)
9. [Partners and stack](#partners-and-stack)
10. [Repository map](#repository-map)

---

## Why NF-01

> The cloud is gone, the satellites are dark and every broadcast tower has fallen silent. What's left is the **NF-01**: a weathered, battery-powered radio-synth with the tactile precision of Teenage Engineering and the dust-worn warmth of WALL-E.

Turn the dial, or type a mood into the field log (*"salty green"*, *"3 AM ash rain, I can't sleep"*, *"copper wire sparking in the bunker"*), and the radio invents a station on the spot: endless, never-repeating music across 28 genres, with no internet connection.

**The idea: split taste from synthesis.** Cloud music models stop working the moment you lose signal, and asking a local LLM to write raw MIDI is slow, fragile and loops after four bars. NF-01 separates the two jobs:

- a **distilled small language model** decides the musical direction (genre, tempo, key, mood, effects) as a short JSON directive of about 100 tokens;
- a **deterministic Rust audio engine** turns that directive into real-time music, clamping every value so the output always stays musical and safe.

| | Raw LLM MIDI / cloud audio | **NF-01 (directive + procedural Rust)** |
|---|---|---|
| **Connectivity** | Cloud GPU, or fragile local loops | **100% offline** on desktop, browser and Android |
| **Output per change** | 800–1,500 tokens per 4-bar clip | **~73–118 tokens** (compact v3 JSON) |
| **Latency, offline** | 4–12 s of dead air on CPU | **2.80 s** p50 on laptop CPU, <1 s on GPU, 0 ms fallback |
| **Model size** | 2B–7B+ parameters | **378 MB** (Qwen3-0.6B v3) to 697 MB (LFM2.5-1.2B) |
| **Playback** | Fixed loop or 30 s clip | **Endless**, evolving harmony and rhythm |
| **Safety** | Off-key notes, audio blow-ups | **Scale-locked**, every DSP value clamped |

### 28 genres, one engine

Each genre has its own groove, swing, chord progressions, scales (including Japanese `hirajoshi` and `in-sen`, microtonal `maqam bayati` and just intonation) and instrument rack:

| Family | Genres | Signature sound |
|---|---|---|
| **Atmospheric & chamber** | ambient, dark-ambient, drone, classical, neo-classical | Grand piano, cello, strings, harp, pipe organ, beating drones |
| **Warm & organic** | lofi-hiphop, jazz, bossa-nova, soul-funk, reggae-dub, downtempo, afrobeat | Upright bass, Rhodes, vibraphone, nylon guitar, clavinet, brass, dub echo |
| **Club & electronic** | berlin-techno, minimal-techno, dub-techno, acid-house, house, deep-house, melodic-techno | 24 dB ladder 303 acid, 909/808 kits, supersaw, BBD chorus |
| **Retro, dream & rock** | synthwave, vaporwave, shoegaze, post-rock, rock | PWM pads, FM bells, overdriven guitars, wall-of-sound reverb |
| **Bass & breakbeat** | trap, dubstep, drum-and-bass, liquid-dnb | 808 sub, wobble bass, 172 BPM breakbeats |

---

## Showcase

One Rust workspace compiles to three apps. All three share the same screen renderer (`@nullfunk/screen`) and the same AI layer (`@nullfunk/inference`).

### 1. 3D web studio and film (`apps/web`) · [live](https://nullfunk.pixeletes.com)

The presentation *is* the app. It opens with a 2-minute narrated film in which holographic Victor and Imanol present the device (voices cloned offline with Chatterbox TTS). Then it hands over to **Explore**, a real-time studio wired both ways to the live Rust synth running as WebAssembly in the browser.

- **Tactile controls:** turn the TUNE and VOLUME knobs (with detent clicks) or press the backlit keys 1–6 for preset stations.
- **Synth overlay (`TAB`):** all 28 genres, 7 live effect faders, 12 screen modes, 7 palettes and the field-log prompt.
- **Screen:** an audio-reactive display. The default *Mono Deck* mode shows a spectrum ridgeline and a morphing 3D wireframe.

<table>
  <tr>
    <td align="center" width="50%">
      <img src="assets/screenshots/web-film-live-demo.png" alt="Live demo: the synth switching stations on the device" width="100%" /><br />
      <sub><strong>Live demo:</strong> the Rust synth switching stations in real time.</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/screenshots/web-film-json-directive.png" alt="A prompt turned into a DjDirective JSON, laid out on the studio floor" width="100%" /><br />
      <sub><strong>Prompt → directive:</strong> <em>"orange dust drifting across the dry basin"</em> becomes microtonal D maqam bayati.</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="assets/screenshots/web-film-offline.png" alt="Low-angle shot of the device with the tape-reel screen mode" width="100%" /><br />
      <sub><strong>100% offline:</strong> plays in a browser, on a laptop or on an Android phone.</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/screenshots/web-film-partners.png" alt="Holographic presenters with the hackathon partners laid out on the floor" width="100%" /><br />
      <sub><strong>Partners:</strong> Google DeepMind, Distil Labs, Tavily and Aikido, on the studio floor.</sub>
    </td>
  </tr>
</table>

<p align="center">
  <img src="assets/screenshots/web-nf01-synth-overlay.png" alt="The synth overlay opened with TAB" width="100%" /><br />
  <sub><strong>Synth overlay (<code>TAB</code>):</strong> genre bank, effect faders, screen modes, palettes and the field-log prompt.</sub>
</p>

### 2. Desktop app and MCP radio (`crates/audio-engine`, `crates/radio-director`)

A native Rust app (`eframe`) with low-latency audio (`cpal`), MIDI/WAV export, 8 one-click demo presets and an autonomous station brain controlled over MCP (stdio JSON-RPC). The station brain simulates a living wasteland (time of day, weather, solar storms, battery charge) and shapes the broadcast around it.

<p align="center">
  <img src="assets/screenshots/desktop-gui.png" alt="NF-01 desktop app" width="100%" />
</p>

### 3. Android pocket radio (`apps/android`)

A native arm64 app for Android 10+ (tested on a Pixel 9 Pro, 16 KB page-size aligned for Android 15/16): Rust audio over JNI, optional on-device `llama.cpp` for the DJ model, and the same screen renderer, all fully offline.

<table>
  <tr>
    <td align="center" width="50%">
      <img src="assets/screenshots/android-landscape-wave.png" alt="Android landscape faceplate in Mono Wave mode with on-device Qwen3-0.6B ready" width="100%" /><br />
      <sub>Full-bleed landscape Mono Wave display with on-device Qwen3-0.6B v3 active.</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/screenshots/android-landscape-synth.png" alt="Android landscape synth overlay with 28 genres, 7 DSP faders, palettes, and mood chips" width="100%" /><br />
      <sub>Slide-up Synth sheet: 28-station genre picker, 7 live DSP faders, screen modes, and mood chips.</sub>
    </td>
  </tr>
</table>

---

## Hardware design

Modelled from scratch in Blender 5.2 (`labs/3d-model/nf01/nf01_scene.blend`): a brushed gunmetal wedge with salt-rust patina on the lower edge, an engraved `NULLFUNK` side badge and 3.5 mm jack, six backlit keys, knurled chrome and ribbed knobs, and a recessed 3:2 glass display. The same scene is exported to the web studio.

<table>
  <tr>
    <td align="center" width="50%">
      <img src="apps/web/public/reference/nf01_hero.png?v=2" alt="Blender render, hero view" width="100%" /><br />
      <sub>Hero view</sub>
    </td>
    <td align="center" width="50%">
      <img src="apps/web/public/reference/nf01_detail.png?v=2" alt="Blender render, knob detail" width="100%" /><br />
      <sub>Knob and glass detail</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="apps/web/public/reference/nf01_side.png?v=2" alt="Blender render, side profile" width="100%" /><br />
      <sub>Side profile, jack and engraving</sub>
    </td>
    <td align="center" width="50%">
      <img src="apps/web/public/reference/nf01_topdown.png?v=2" alt="Blender render, top-down" width="100%" /><br />
      <sub>Control surface</sub>
    </td>
  </tr>
</table>

<details>
<summary><strong>More: low-angle render and schematics</strong></summary>

<br />

<p align="center">
  <img src="apps/web/public/reference/nf01_lowangle.png?v=2" alt="Blender render, low angle" width="800" />
</p>

<p align="center">
  <img src="assets/concept-hardware-schematic.svg" alt="Hardware schematic" width="760" />
</p>

<p align="center">
  <img src="assets/ui-radio-faceplate.svg" alt="Radio faceplate UI" width="760" />
</p>

<p align="center">
  <img src="assets/ui-dj-console.svg" alt="DJ console UI" width="760" />
</p>

</details>

---

## Posters

Four posters of the NF-01, rendered in Blender (Cycles) from the same scene, with the app's own Mono Deck screen on the display. Click any poster for the full size (1600 × 2400).

<table>
  <tr>
    <td align="center" width="25%">
      <a href="assets/posters/nf01-poster-hero.jpg"><img src="assets/posters/nf01-poster-hero.jpg" alt="NF-01 poster: hero" width="100%" /></a><br />
      <sub><strong>Hero</strong></sub>
    </td>
    <td align="center" width="25%">
      <a href="assets/posters/nf01-poster-blueprint.jpg"><img src="assets/posters/nf01-poster-blueprint.jpg" alt="NF-01 poster: blueprint" width="100%" /></a><br />
      <sub><strong>Blueprint</strong></sub>
    </td>
    <td align="center" width="25%">
      <a href="assets/posters/nf01-poster-paper.jpg"><img src="assets/posters/nf01-poster-paper.jpg" alt="NF-01 poster: paper" width="100%" /></a><br />
      <sub><strong>Paper</strong></sub>
    </td>
    <td align="center" width="25%">
      <a href="assets/posters/nf01-poster-macro.jpg"><img src="assets/posters/nf01-poster-macro.jpg" alt="NF-01 poster: macro" width="100%" /></a><br />
      <sub><strong>Macro</strong></sub>
    </td>
  </tr>
</table>

<sub>Sources: <code>labs/poster/</code> (layouts and the headless Blender render script).</sub>

---

## Quickstart

> **Nothing to install:** the web studio (film, holograms, live Rust synth) runs at **[nullfunk.pixeletes.com](https://nullfunk.pixeletes.com)**. The in-browser AI model isn't hosted there; run it locally (below) for that.

### 1. Download the models (optional)

The distilled v3 model is on Hugging Face at [`imanolgo/nullfunk-dj-v3-qwen3-0.6b`](https://huggingface.co/imanolgo/nullfunk-dj-v3-qwen3-0.6b), as WebGPU ONNX (`q4f16`, 538 MB) and GGUF (`Q4_K_M`, 378 MB). Without it, everything still runs on the built-in 0 ms Rust fallback.

```bash
./distil/download_models.sh          # both formats
./distil/download_models.sh onnx     # WebGPU ONNX only (web)
./distil/download_models.sh gguf     # GGUF only (Android, llama-server)
```

### 2. Web studio (`apps/web`)

One command (starts `llama-server`, builds the WASM core and installs npm deps if missing, opens the browser, stops everything on Ctrl+C):

```bash
scripts/start-web.sh                 # dev server
scripts/start-web.sh --rebuild-wasm  # after changing the Rust core
scripts/start-web.sh --preview       # production build
```

Or by hand:

```bash
# optional: local model server for AI steering (skip it to use the built-in fallback)
llama-server -m distil/nullfunk-dj-v3-qwen3-0.6b-q4.gguf --jinja --reasoning off \
  --host 127.0.0.1 --port 8080 -t 4 -c 2048

cd apps/web
npm install
npm run dev
```

Watch the film or click **Explore**. Drag the knobs, press keys **1–6**, or press **`TAB`** for the synth overlay and prompt (`Esc` closes it).

### 3. Desktop app

Starts a local `llama-server` (Vulkan GPU if available, otherwise CPU), opens the native app and stops the server on exit:

```bash
scripts/start-desktop.sh       # v3 model + workspace build, starts at 91.3 MHz
scripts/start-desktop.sh 94.2  # or tune straight to Berlin Techno

# legacy launcher (labs/audio-engine build)
./start-nullfunk.sh          # starts at 91.3 MHz (Lo-Fi Shelter)
./start-nullfunk.sh 94.2     # or tune straight to Berlin Techno
```

Both `scripts/` launchers reuse an `llama-server` that is already running and fall back to the built-in Rust director if the model or binary is missing. Overrides: `NULLFUNK_MODEL` (GGUF path), `NULLFUNK_SLM_THREADS`, `LLAMA_SERVER_BIN`, and `NULLFUNK_NO_LLM=1` to skip the model.

Prompts to try:
- **Moods:** `salty green` · `spicy berlin` · `velvet rust` · `burnt honey`
- **Scenes:** `It's 3 AM, ash rain on the roof, I can't sleep` · `copper wire sparking in the bunker`
- **Live edits:** `Stay on this station, drop the drums and leave just the haze`
- **Scales:** `Give me dark E phrygian 303 acid from the reactor basement` · `orange dust drifting across the dry basin`

### 4. Android app

Build steps, NDK setup and pushing the model to the phone are in [`apps/android/README.md`](apps/android/README.md):

```bash
cd apps/android
gradle assembleDebug   # set LLAMA_CPP_DIR=/path/to/llama.cpp for on-device GGUF
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

### 5. Tests, WebAssembly build and MCP CLI

```bash
cargo test --workspace

# rebuild the WebAssembly core
cargo build --release --target wasm32-unknown-unknown -p nullfunk-wasm
wasm-bindgen --target web --out-dir packages/wasm-pkg \
  target/wasm32-unknown-unknown/release/nullfunk_wasm.wasm

# the autonomous station brain over MCP
cargo run -p nullfunk-radio-director -- status
cargo run -p nullfunk-radio-director -- direct --prompt "salty green" \
  --engine-bin target/release/nullfunk-audio-engine
```

---

## Architecture

### One workspace, three targets

A single safe Rust workspace compiles to WebAssembly, an Android arm64 library and desktop binaries. Two shared TypeScript packages provide the screen and the AI layer everywhere.

```mermaid
flowchart TB
    subgraph RUST["Safe Rust workspace (crates/) · #![forbid(unsafe_code)]"]
        AE["audio-engine<br/>28 genres · SoundFont2 · ladder filter<br/>plate reverb · tape echo · compressor · limiter"]
        RD["radio-director<br/>world state · show scheduler<br/>prompt builder · offline fallback"]
        WASM["nullfunk-wasm<br/>708 KB .wasm"]
        ANDR["nullfunk-android<br/>arm64 JNI .so (16 KB aligned)"]
        AE --> WASM
        RD --> WASM
        AE --> ANDR
        RD --> ANDR
    end

    subgraph SHARED["Shared TypeScript packages (packages/)"]
        SCR["@nullfunk/screen<br/>audio-reactive display · 12 modes · 7 palettes"]
        INF["@nullfunk/inference<br/>4-tier model selection<br/>android → local llama → browser → fallback"]
    end

    subgraph WEB["apps/web"]
        AW["AudioWorklet (Rust synth)"]
        R3F["Three.js studio · film · synth overlay"]
        WASM --> AW --> R3F
        SCR --> R3F
        INF --> AW
    end

    subgraph ANDROID["apps/android"]
        AT["AudioTrack"]
        LLAMA["on-device llama.cpp"]
        WV["offline WebView screen"]
        ANDR --> AT
        ANDR --> WV
        LLAMA --> WV
        SCR --> WV
    end
```

### Audio pipeline

No `unsafe` code and no external plugins: every note, filter and mastering stage runs in real time inside `crates/audio-engine`.

```mermaid
flowchart LR
    SEQ["Sequencer<br/>28-genre grooves · swing · polymetric drift"] --> VOICES["Voices<br/>SoundFont2 · virtual analog · FM"]
    VOICES --> TRACK["Per track<br/>filter · chorus · sidechain"]
    TRACK --> SENDS["Sends<br/>tape echo · plate reverb"]
    TRACK --> BUS["Radio bus<br/>filter · tape wear · static"]
    SENDS --> BUS
    BUS --> MASTER["Master<br/>mono sub · EQ · compressor · limiter"]
```

### Four inference tiers

`@nullfunk/inference` picks the fastest backend available and reports its state (loading → thinking → generating → ready) to the screen:

1. **On-device Android:** `llama.cpp` running the GGUF model on ARM64.
2. **Local server:** `llama-server` on `127.0.0.1:8080` (GPU or CPU).
3. **In the browser:** WebGPU ONNX (`@huggingface/transformers`) or WASM GGUF (`@wllama/wllama`).
4. **Fallback:** the 0 ms rule-based director compiled into the Rust core.

For v3 we generated a 3,500-row Gemini teacher dataset (`distil/build_dataset_v3.py`, balanced across all 28 genres) and a compact JSON wire format with one- and two-letter keys:

```json
{"s":"NF-01 // ASH-RAIN","l":"Ash falls on the roof. Sleep tight and let the signal carry you.","g":"ambient","b":64,"k":"D dorian","e":0.24,"m":0.32,"fm":"lp","fc":1400,"fr":0.18,"rs":0.35,"tw":0.48,"dm":0.45,"rm":0.76,"tb":6,"mr":["drums"]}
```

Result: **~26–29% fewer output tokens**, **2.2× faster on CPU** (2.80 s p50) and **+38% constraint accuracy**, at 378 MB. Export pipeline: [`distil/export_onnx_q4f16.sh`](distil/export_onnx_q4f16.sh).

---

## Offline model benchmarks

24 prompts (moods, scenes, live edits, explicit genre and scale requests, auto-DJ transitions), run fully offline on an Intel Core i7-10710U (4 threads) with an NVIDIA GTX 1650 Max-Q (Vulkan). Method and raw results: [`distil/BENCHMARKS_V2.md`](distil/BENCHMARKS_V2.md) · [`distil/HF_MODEL_CARD_V3.md`](distil/HF_MODEL_CARD_V3.md).

| Model | Size | GPU p50 | CPU p50 | Valid JSON | No jargon | Right BPM | Constraints | Best for |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| **Qwen3-0.6B v3** (GGUF Q4_K_M) | **378 MB** | <1.0 s | **2.80 s** | **24/24** | **24/24** | **24/24** | 7/8 | Android, CPU, browser (wllama) |
| Qwen3-0.6B v3 (ONNX q4f16) | 538 MB | ~1.3–1.8 s* | 11.7 s* | 21/24 | 24/24 | 21/24 | 5/8 | Browser WebGPU |
| LFM2.5-1.2B v2 (GGUF Q4_K_M) | 697 MB | **2.05 s** | 12.75 s | 24/24 | 24/24 | 24/24 | **8/8** | Desktop GPU |
| Qwen3.5-0.8B v2 (GGUF Q4_K_M) | 510 MB | 1.69 s | 5.92 s | 24/24 | 24/24 | 22/24 | 6/8 | Mobile / CPU alternative |
| *Baseline: Qwen3-0.6B v2* | 378 MB | 1.38 s | 6.23 s | 24/24 | 23/24 | 22/24 | 4/8 | Pre-v3 baseline |

<sub>*ONNX q4f16 targets WebGPU in Chrome; on CPU-only devices use the GGUF model.</sub>

### Sample outputs, fully offline (LFM2.5-1.2B)

| Input | Genre · BPM · key · station | DJ log |
|---|---|---|
| `salty green` | downtempo · 84 · D dorian · BRINE & MOSS RELAY | *"Ash rain tapping on the salt-crusted dish tonight. Moss is creeping up the seawall, turning the concrete green. Stay dry out there, friend."* |
| `spicy berlin` | berlin-techno · 136 · E phrygian · SPREE BUNKER 09 | *"Clear sky over the concrete ruins tonight. Found a hot brick stove in the bunker—letting the heat and a little chili spice wake the concrete up."* |
| `It's 3 AM, ash rain on the roof, I can't sleep` | ambient · 68 · F minor · NF-01 // ASH ROOFTOP | *"Ash rain's tapping on the tin roof while the clock ticks past 3. Letting the night air drift over the vents—rest easy, I'll keep the dial warm."* |
| `Solar flare just lit up the sky, sprinting back to the hatch!` | drum-and-bass · 172 · E minor · CORONA RELAY 09 | *"Sky just turned blinding white over the ridge. Keep your head down and sprint for the iron hatch—I'll hold the beacon open till you clear the blast door."* |
| `Stay on this station, drop the drums and leave just the haze` | dub-techno · 114 · F minor · *(drums muted)* | *"Ash rain tapping on the skylight. Pulling the pulse back so the haze can hang over the bunker a little longer. Stay dry out there."* |
| `Give me dark E phrygian 303 acid from the reactor basement` | acid-house · 128 · E phrygian · REACTOR-303 // SUBLEVEL HAZE | *"Clear sky above the hatch, but the cellar pipes are singing low and wet. Pulling cold current from the reactor core for you. Stay warm down there."* |

---

## Security (Aikido)

- **Memory safety:** `#![forbid(unsafe_code)]` across the Rust audio engine and director.
- **Untrusted model output:** every numeric field and enum is validated and clamped in `schema.rs` before it reaches the synth, so model output can never cause panics, NaN blow-ups, filter self-oscillation or hangs.
- **No secrets in code:** optional online keys load from environment variables (`.env` is gitignored). Offline mode only talks to `127.0.0.1`. A pre-commit hook guards against regressions.
- **Final Aikido scan** of `nullfunk` on `main`: **54 issues solved**; remaining: 0 critical · 1 high · 2 medium · 1 low. [Screenshot](assets/screenshots/aikido-final-scan.png) and full log in [`SECURITY.md`](SECURITY.md#final-aikido-scan-scan-3-submission).

---

## Partners and stack

| Partner | Role in NF-01 | Track |
|---|---|---|
| **Distil Labs** | Synthetic data, LLM-as-a-judge evaluation and distillation of Qwen3-0.6B, Qwen3.5-0.8B and LFM2.5-1.2B into offline GGUF and WebGPU ONNX models. | Main track: *Going Offline* |
| **Google DeepMind** | Built with Gemini and the Antigravity agent; Gemini generated the 3,500-row teacher dataset. | Side challenge: *Best use of Gemini* |
| **Tavily** | Music-theory, scale and genre research that grounds the 28-genre engine. | Side challenge: *Best use of Tavily* |
| **Aikido** | Code (SAST), dependency and secret scanning, with remediation tracked in `SECURITY.md`. | Side challenge: *Most Secure Build* |

- **Audio core:** Rust (edition 2024), `rustysynth` (SoundFont2), `cpal`, `hound`, `midir`, `eframe`, `wasm-bindgen`, Android NDK.
- **Offline AI:** Distil Labs, `llama.cpp` / `llama-server`, `@huggingface/transformers` (WebGPU ONNX), `@wllama/wllama` (WASM GGUF), Hugging Face Hub.
- **3D web:** React 19, TypeScript, Vite, Three.js / React Three Fiber, Blender 5.2, Chatterbox TTS (offline voice cloning).
- **Mobile:** Kotlin, Android SDK 35 / NDK 27, CMake, `AudioTrack`, `WebViewAssetLoader`.

---

## Repository map

```text
nullfunk/
├── crates/
│   ├── audio-engine/       # Rust procedural audio engine and DSP (28 genres)
│   ├── radio-director/     # station brain: world state, scheduler, MCP, offline fallback
│   ├── nullfunk-wasm/      # WebAssembly build of the engine + director
│   └── nullfunk-android/   # Android arm64 JNI bridge
├── packages/
│   ├── wasm-pkg/           # compiled .wasm + TypeScript bindings
│   ├── screen/             # shared audio-reactive display (12 modes, 7 palettes)
│   └── inference/          # 4-tier model selection + live model status
├── apps/
│   ├── web/                # 3D studio, narrated film and synth overlay
│   └── android/            # offline Android app + on-device llama.cpp
├── distil/                 # datasets, configs, model export and benchmarks
├── assets/                 # logos, renders, demo presets, screenshots
├── labs/                   # R&D: Blender model, voice lab, visual experiments
├── tools/                  # benchmark harnesses and local tooling
├── scripts/                # start-web.sh · start-desktop.sh (model + app launchers)
├── start-nullfunk.sh       # legacy desktop launcher (labs build)
├── ARCHITECTURE.md         # deep dive: architecture, DSP, DjDirective contract
└── SECURITY.md             # Aikido audit log
```

**Further reading:** [`ARCHITECTURE.md`](ARCHITECTURE.md) · [`apps/web/README.md`](apps/web/README.md) · [`apps/android/README.md`](apps/android/README.md) · [`distil/BENCHMARKS_V2.md`](distil/BENCHMARKS_V2.md) · [`distil/HF_MODEL_CARD_V3.md`](distil/HF_MODEL_CARD_V3.md) · [`assets/demo-presets/README.md`](assets/demo-presets/README.md) · [`SECURITY.md`](SECURITY.md)

---

<div align="center">

Built at **BIG BERLIN HACK 2026** with Rust, Distil Labs, Google DeepMind (Gemini + Antigravity), Tavily and Aikido.<br />
**Team `techno-oligarchs`**: [Victor Diaz](https://github.com/victordiaz) &amp; [Imanol Gomez](https://github.com/ImanolGo)

</div>
