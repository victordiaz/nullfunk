# NULLFUNK NF-01 — 2-Minute Interactive Demo & Video Script

- **Total runtime:** `2:00` (`120.0 s`)
- **Presenters:** Victor (`A`) & Imanol (`B`), holographic avatars beside the NF-01 in `apps/web`
- **Voices:** Cloned on the fly via local offline Chatterbox TTS (`tools/chatterbox_server.py` + `labs/voice-lab/voices/victor.wav` & `imanol.wav`)
- **Structure:** Intro (`0:00–0:04`) -> **The Why** (`0:04–0:25.5`) -> **The What + Live Offline Demo** (`0:25.5–1:07`) -> **The How: Stack, Process & Partners** (`1:07–1:50`) -> Outro (`1:50–2:00`)
- **Pacing:** ~2.3 words/sec spoken delivery with 3 dedicated **no-narration live offline demo windows** (`0:36.5–0:42.5` knobs/dial sweep, `0:51–0:58.5` Preset 01 Classical, `0:58.5–1:07` Preset 02 Acid 303) — 100% offline with zero live LLM connection required, replaying the first two prerecorded pairs from `assets/demo-presets/`.

---

## 1. Beat-by-Beat Production Script (`2:00`)

### Intro (`0:00 – 0:04`)

- **Beat `00` (`0:00 – 0:04`, `4.0 s`) · Silence + Power-On SFX**
  - **Camera:** `introMacro` (shallow DOF `2.2`, tight on the NF-01 OLED bezel as power snaps on)
  - **Avatars:** `A: idle`, `B: idle`
  - **Audio:** `audio/sfx/intro-poweron.mp3` (soft relay click + tube warm-up), music `off`
  - **Overlay (`intro`):** `NULLFUNK NF-01` · `Team techno-oligarchs · BIG BERLIN HACK 2026`

---

### Act I — The Why (`0:04 – 0:25.5`)

- **Beat `01` (`0:04 – 0:15`, `11.0 s`) · Victor (`A`)**
  > "Hi, I'm Victor. Imagine all the satellites and broadcast towers are gone, and this weathered box is the last radio left. This is NULLFUNK NF-01."
  - **Camera:** `heroGlide` (smooth slider reveal of the full radio and both holograms, DOF `1.0`)
  - **Avatars:** `A: open`, `B: listen` (`present: 'A'`)
  - **Audio:** `audio/narration/line-01.mp3`, subtle ambient radio bed fading in
  - **Overlay (`why`):** `THE WHY` · `100% offline post-apocalyptic radio-synth`

- **Beat `02` (`0:15 – 0:25.5`, `10.5 s`) · Imanol (`B`)**
  > "I'm Imanol. Cloud music models stop working the second you lose signal, and asking a local model to write raw MIDI is slow. So we split the job."
  - **Camera:** `imanolMedium` (DOF `1.7`)
  - **Avatars:** `A: agree`, `B: passionate` (`present: 'B'`)
  - **Audio:** `audio/narration/line-02.mp3`, low music bed
  - **Overlay (`why-thesis`):** `ARCHITECTURE SPLIT` · `Tiny DJ SLM (~100 tokens) -> Deterministic Rust DSP`

---

### Act II — The What + Live Offline Demo (`0:25.5 – 1:07`)

> **Offline guarantee:** Everything in Act II runs 100% offline in the browser WASM Rust engine with **no connected LLM required**. After sweeping the knobs/dial, it replays the first two prerecorded input/output pairs from `assets/demo-presets/` (`01_chamber_classical.json` and `02_acid_reactor_303.json`), showing each typed example input followed by its corresponding `DjDirective` JSON overlay and live synthesized audio.

- **Beat `03` (`0:25.5 – 0:36.5`, `11.0 s`) · Victor (`A`)**
  > "A pure Rust audio engine generates endless music across twenty-eight genres right on the device. Turn the dial, and every station is synthesized live."
  - **Camera:** `dialMacro` (tight on the chrome TUNE knob rotating with detent clicks, DOF `2.1`)
  - **Avatars:** `A: rightOpen`, `B: listen` (`present: 'A'`)
  - **Audio:** `audio/narration/line-03.mp3` + `audio/sfx/dial-tune.mp3`
  - **Overlay (`demo-dial`):** `28 GENRES · LIVE RUST SYNTH` · `Zero pre-recorded loops · 708 KB WebAssembly`

- **Beat `demo1` (`0:36.5 – 0:42.5`, `6.0 s`) · LIVE DEMO WINDOW 1 — Knobs & Dial Sweep (No Narration)**
  - **Action:** Unmute the live `NullfunkWasm` `AudioWorklet` synth at full volume. Auto-step presets: `Berlin Techno (132 BPM)` (2s) -> `Acid House 303 (126 BPM)` (2s) -> `Smoke Jazz (116 BPM)` (2s). OLED flips from `Wireframe` to `Spectrum`.
  - **Camera:** `displayMacro` (tight on the glowing OLED screen and backlit keys 1-6, DOF `1.8`)
  - **Avatars:** `A: listen`, `B: agree`
  - **Overlay (`demo-live-dial`):**
    - Top badge: `LIVE DEMO · AUDIO UNMUTED`
    - Step caption updates in sync with preset switches:
      - `0:36.5`: `Preset 1 · Berlin Techno · 132 BPM · ZDF Ladder + 909 Kit`
      - `0:38.5`: `Preset 2 · Acid House 303 · 126 BPM · Resonant Filter Sweep`
      - `0:40.5`: `Preset 5 · Smoke Jazz · 116 BPM · SoundFont2 Rhodes + Walking Bass`

- **Beat `04` (`0:42.5 – 0:51.0`, `8.5 s`) · Imanol (`B`) — Prompt Intro + Typing Preset 01**
  > "You can also type a scene or a feeling. Watch how two short phrases turn into live JSON directives—completely offline."
  - **Camera:** `displayMacro` (DOF `1.7`)
  - **Avatars:** `A: listen`, `B: raised` (`present: 'B'`)
  - **Audio:** `audio/narration/line-04.mp3` + `audio/sfx/holo-chime.mp3`, subtle bed
  - **Overlay (`demo-prompt`):**
    - Kicker: `LIVE DEMO · OFFLINE PRESET 01 / 02`
    - Prompt bar types out live (example input 01): `PROMPT "rain on the cracked conservatory glass"`

- **Beat `demo2a` (`0:51.0 – 0:58.5`, `7.5 s`) · LIVE DEMO WINDOW 2A — Offline Preset 01 (`01_chamber_classical.json`)**
  - **Action:** Live WASM synth unmutes and applies the exact prerecorded JSON from `assets/demo-presets/01_chamber_classical.json` via `wasmAudio.applyDirectiveJson(...)` (no live LLM needed). OLED switches to `OP-1 Rig` dual spinning tape reels.
  - **Camera:** `chassisSweep` (slow glide across OLED, knobs, and grille, DOF `1.8`)
  - **Avatars:** `A: agree`, `B: open`
  - **Overlay (`json-preset-1`):**
    - Header: `OFFLINE PRESET 01 · QWEN3-0.6B V3` · `OFFLINE AUDIO LIVE`
    - Prompt: `PROMPT "rain on the cracked conservatory glass"`
    - Streaming `DjDirective` JSON from `assets/demo-presets/01_chamber_classical.json`:
      - `station_name: "CONSERVATORY RUIN // CHAMBER"`, `genre: "classical"`, `bpm: 94`, `key: "D harmonic minor"`, `reverb_mix: 0.62`, `muted_roles: ["drums", "dub-stab"]`

- **Beat `demo2b` (`0:58.5 – 1:07.0`, `8.5 s`) · LIVE DEMO WINDOW 2B — Offline Preset 02 (`02_acid_reactor_303.json`)**
  - **Action:**
    - `0:58.5 – 1:00.7` (`2.2 s`): Overlay shows the second example input typing out live: `PROMPT "copper wire sparking in the bunker"` while Preset 01 keeps playing.
    - `1:00.7 – 1:07.0` (`6.3 s`): Applies `assets/demo-presets/02_acid_reactor_303.json` via `wasmAudio.applyDirectiveJson(...)` — live Rust synth snaps from chamber classical into punchy 126 BPM 303 Acid House, OLED switches to `Spectrum`, and the corresponding `DjDirective` JSON streams onto the glass overlay.
  - **Camera:** `displayMacro` (DOF `1.8`)
  - **Avatars:** `A: open`, `B: agree`
  - **Overlay (`json-preset-2`):**
    - Phase 1 (`0.0–2.2 s`): `LIVE DEMO · OFFLINE PRESET 02 / 02` · typing `PROMPT "copper wire sparking in the bunker"`
    - Phase 2 (`2.2–8.5 s`): `OFFLINE PRESET 02 · QWEN3-0.6B V3` · streaming `DjDirective` JSON from `assets/demo-presets/02_acid_reactor_303.json`:
      - `station_name: "ACID REACTOR // 303 CORE"`, `genre: "acid-house"`, `bpm: 126`, `key: "A minor"`, `energy: 0.86`, `filter_resonance: 0.54`, `muted_roles: []`

---

### Act III — The How: Stack, Process & Partners (`1:07 – 1:50`)

- **Beat `05` (`1:07 – 1:18`, `11.0 s`) · Victor (`A`)**
  > "Under the hood, one safe Rust codebase with zero unsafe code compiles to WebAssembly for this 3D studio, to a desktop app, and to a native Android library."
  - **Camera:** `victorMedium` (DOF `1.6`)
  - **Avatars:** `A: chat`, `B: agree` (`present: 'A'`)
  - **Audio:** `audio/narration/line-05.mp3`, soft bed
  - **Overlay (`stack`):**
    - `ONE SAFE RUST WORKSPACE (#![forbid(unsafe_code)])`
    - `crates/audio-engine + crates/radio-director ->`
    - `708 KB WASM (Three.js / R3F)` · `Desktop GUI + MCP` · `Android arm64 JNI (16 KB aligned)`

- **Beat `06` (`1:18 – 1:31`, `13.0 s`) · Imanol (`B`)**
  > "We built the whole project using Google DeepMind models and the Antigravity agent. Gemini also generated our training set, which we distilled with Distil Labs into a 378 megabyte offline DJ."
  - **Camera:** `imanolMedium` (DOF `1.6`)
  - **Avatars:** `A: listen`, `B: passionate` (`present: 'B'`)
  - **Audio:** `audio/narration/line-06.mp3`, soft bed
  - **Overlay (`partners-ai`):**
    - `GOOGLE DEEPMIND` — Built end-to-end with Gemini models & Antigravity agent + 3,500-row teacher dataset
    - `DISTIL LABS` — Distilled `Qwen3-0.6B v3` (378 MB GGUF, `2.8s` CPU, 100% strict JSON) & `LFM2.5-1.2B` (`2.05s` GPU)

- **Beat `07` (`1:31 – 1:42`, `11.0 s`) · Victor (`A`)**
  > "Tavily grounded our twenty-eight genres and microtonal scales with live music theory research, and Aikido audited our code and dependencies for security."
  - **Camera:** `twoShotCalm` (wide balanced two-shot of Victor & Imanol with the NF-01 centered, DOF `1.1`)
  - **Avatars:** `A: open`, `B: agree`
  - **Audio:** `audio/narration/line-07.mp3` + `audio/sfx/holo-chime.mp3`, soft bed
  - **Overlay (`partners`):**
    - `GOOGLE DEEPMIND` — Built with Gemini & Antigravity + 3,500-row teacher set
    - `DISTIL LABS` — Offline 378 MB `Qwen3-0.6B v3` & `LFM2.5-1.2B` SLMs
    - `TAVILY` — Music theory, modal & microtonal scale research
    - `AIKIDO` — SAST, dependency CVE scan & secret hygiene

- **Beat `08` (`1:42 – 1:50`, `8.0 s`) · Imanol (`B`)**
  > "Put it in airplane mode on a laptop, a browser, or an Android phone in your pocket, and it keeps playing."
  - **Camera:** `heroLow` (heroic low-angle silhouette of the NF-01, DOF `1.5`)
  - **Avatars:** `A: agree`, `B: open` (`present: 'B'`)
  - **Audio:** `audio/narration/line-08.mp3`, synth starts gently swelling
  - **Overlay (`targets`):** `100% AIRPLANE MODE` · `Web 3D (WASM + WebGPU) · Android Pixel (llama.cpp) · Desktop`

---

### Outro (`1:50 – 2:00`)

- **Beat `09` (`1:50 – 1:55.5`, `5.5 s`) · Victor (`A`)**
  > "The airwaves are dead. The radio plays on. Thanks for listening."
  - **Camera:** `pullbackWide` (slow wide pullback revealing the studio floor, DOF `0.9`)
  - **Avatars:** `A: wave`, `B: wave`
  - **Audio:** `audio/narration/line-09.mp3`, music `swell`
  - **Overlay (`outro`):** `NULLFUNK NF-01` · `Team techno-oligarchs`

- **Beat `outro` (`1:55.5 – 2:00`, `4.5 s`) · Hold & Fade**
  - **Camera:** `outroHold` (DOF `1.2`)
  - **Avatars:** `A: idle`, `B: idle`
  - **Audio:** `audio/sfx/outro-resolve.mp3`, music `fade`
  - **Overlay (`outro`):** `The airwaves are dead. The radio plays on.` · `github.com/victordiaz/nullfunk`

---

## 2. Drop-In Timeline Data (`apps/web/src/film/tour.ts`)

This exact array maps directly to `apps/web/src/film/tour.ts` (using `demoCue` to trigger live offline `NullfunkWasm` preset switches and prerecorded `assets/demo-presets/` pairs with zero live LLM dependency):

```ts
export type DemoCue =
  | 'dial-sweep'      // unmute live WASM synth, cycle Berlin Techno -> Acid 303 -> Smoke Jazz
  | 'prompt-preset-1' // type Preset 01 input: "rain on the cracked conservatory glass"
  | 'apply-preset-1'  // unmute live WASM synth, apply assets/demo-presets/01_chamber_classical.json + JSON overlay + OP-1 Rig
  | 'apply-preset-2'; // 2.2s type Preset 02 input ("copper wire sparking in the bunker") -> apply 02_acid_reactor_303.json + JSON overlay + Spectrum

export const DEMO_SCRIPT_2MIN = [
  { id: 'intro', speaker: 'none', text: '', secs: 4.0, A: 'idle', B: 'idle', cam: 'introMacro', sfx: 'audio/sfx/intro-poweron.mp3', overlay: 'intro', music: 'off', bokeh: 2.2 },
  { id: '01', speaker: 'A', text: "Hi, I'm Victor. Imagine all the satellites and broadcast towers are gone, and this weathered box is the last radio left. This is NULLFUNK NF-01.", secs: 11.0, A: 'open', B: 'listen', present: 'A', cam: 'heroGlide', audio: 'audio/narration/line-01.mp3', overlay: 'why', music: 'off', bokeh: 1.0 },
  { id: '02', speaker: 'B', text: "I'm Imanol. Cloud music models stop working the second you lose signal, and asking a local model to write raw MIDI is slow. So we split the job.", secs: 10.5, A: 'agree', B: 'passionate', present: 'B', cam: 'imanolMedium', audio: 'audio/narration/line-02.mp3', overlay: 'why-thesis', music: 'bed', bokeh: 1.7 },
  { id: '03', speaker: 'A', text: 'A pure Rust audio engine generates endless music across twenty-eight genres right on the device. Turn the dial, and every station is synthesized live.', secs: 11.0, A: 'rightOpen', B: 'listen', present: 'A', cam: 'dialMacro', audio: 'audio/narration/line-03.mp3', sfx: 'audio/sfx/dial-tune.mp3', overlay: 'demo-dial', music: 'bed', bokeh: 2.1 },
  { id: 'demo1', speaker: 'none', text: '', secs: 6.0, A: 'listen', B: 'agree', cam: 'displayMacro', overlay: 'demo-live-dial', demoCue: 'dial-sweep', music: 'off', bokeh: 1.8 },
  { id: '04', speaker: 'B', text: 'You can also type a scene or a feeling. Watch how two short phrases turn into live JSON directives—completely offline.', secs: 8.5, A: 'listen', B: 'raised', present: 'B', cam: 'displayMacro', audio: 'audio/narration/line-04.mp3', sfx: 'audio/sfx/holo-chime.mp3', overlay: 'demo-prompt', demoCue: 'prompt-preset-1', music: 'bed', bokeh: 1.7 },
  { id: 'demo2a', speaker: 'none', text: '', secs: 7.5, A: 'agree', B: 'open', cam: 'chassisSweep', overlay: 'json-preset-1', demoCue: 'apply-preset-1', music: 'off', bokeh: 1.8 },
  { id: 'demo2b', speaker: 'none', text: '', secs: 8.5, A: 'open', B: 'agree', cam: 'displayMacro', overlay: 'json-preset-2', demoCue: 'apply-preset-2', music: 'off', bokeh: 1.8 },
  { id: '05', speaker: 'A', text: 'Under the hood, one safe Rust codebase with zero unsafe code compiles to WebAssembly for this 3D studio, to a desktop app, and to a native Android library.', secs: 11.0, A: 'chat', B: 'agree', present: 'A', cam: 'victorMedium', audio: 'audio/narration/line-05.mp3', overlay: 'stack', music: 'bed', bokeh: 1.6 },
  { id: '06', speaker: 'B', text: 'We built the whole project using Google DeepMind models and the Antigravity agent. Gemini also generated our training set, which we distilled with Distil Labs into a 378 megabyte offline DJ.', secs: 13.0, A: 'listen', B: 'passionate', present: 'B', cam: 'imanolMedium', audio: 'audio/narration/line-06.mp3', overlay: 'partners-ai', music: 'bed', bokeh: 1.6 },
  { id: '07', speaker: 'A', text: 'Tavily grounded our twenty-eight genres and microtonal scales with live music theory research, and Aikido audited our code and dependencies for security.', secs: 11.0, A: 'open', B: 'agree', cam: 'twoShotCalm', audio: 'audio/narration/line-07.mp3', sfx: 'audio/sfx/holo-chime.mp3', overlay: 'partners', music: 'bed', bokeh: 1.1 },
  { id: '08', speaker: 'B', text: 'Put it in airplane mode on a laptop, a browser, or an Android phone in your pocket, and it keeps playing.', secs: 8.0, A: 'agree', B: 'open', present: 'B', cam: 'heroLow', audio: 'audio/narration/line-08.mp3', overlay: 'targets', music: 'bed', bokeh: 1.5 },
  { id: '09', speaker: 'A', text: 'The airwaves are dead. The radio plays on. Thanks for listening.', secs: 5.5, A: 'wave', B: 'wave', cam: 'pullbackWide', audio: 'audio/narration/line-09.mp3', overlay: 'outro', music: 'swell', bokeh: 0.9 },
  { id: 'outro', speaker: 'none', text: '', secs: 4.5, A: 'idle', B: 'idle', cam: 'outroHold', sfx: 'audio/sfx/outro-resolve.mp3', overlay: 'outro', music: 'fade', bokeh: 1.2 },
] as const;
```

---

## 3. Generate Cloned Voices On the Fly (Local Chatterbox TTS)

Start the local Chatterbox server (`tools/chatterbox_server.py`) and synthesize all 9 spoken lines using Victor's and Imanol's reference clips in `labs/voice-lab/voices/`:

```bash
# Terminal 1: start offline Chatterbox TTS server on 127.0.0.1:8765
uv run --python 3.11 tools/chatterbox_server.py

# Terminal 2: synthesize all 9 lines into apps/web/public/audio/narration/
python3 - <<'PY'
import json, subprocess, urllib.request
from pathlib import Path

OUT = Path("apps/web/public/audio/narration")
OUT.mkdir(parents=True, exist_ok=True)

LINES = [
    ("01", "clip:victor.wav", "Hi, I'm Victor. Imagine all the satellites and broadcast towers are gone, and this weathered box is the last radio left. This is NULLFUNK NF-01."),
    ("02", "clip:imanol.wav", "I'm Imanol. Cloud music models stop working the second you lose signal, and asking a local model to write raw MIDI is slow. So we split the job."),
    ("03", "clip:victor.wav", "A pure Rust audio engine generates endless music across twenty-eight genres right on the device. Turn the dial, and every station is synthesized live."),
    ("04", "clip:imanol.wav", "You can also type a scene or a feeling. Watch how two short phrases turn into live JSON directives—completely offline."),
    ("05", "clip:victor.wav", "Under the hood, one safe Rust codebase with zero unsafe code compiles to WebAssembly for this 3D studio, to a desktop app, and to a native Android library."),
    ("06", "clip:imanol.wav", "We built the whole project using Google DeepMind models and the Antigravity agent. Gemini also generated our training set, which we distilled with Distil Labs into a 378 megabyte offline DJ."),
    ("07", "clip:victor.wav", "Tavily grounded our twenty-eight genres and microtonal scales with live music theory research, and Aikido audited our code and dependencies for security."),
    ("08", "clip:imanol.wav", "Put it in airplane mode on a laptop, a browser, or an Android phone in your pocket, and it keeps playing."),
    ("09", "clip:victor.wav", "The airwaves are dead. The radio plays on. Thanks for listening."),
]

for idx, ref, text in LINES:
    payload = json.dumps({
        "text": text,
        "reference": ref,
        "model": "turbo",
        "exaggeration": 0.45,
        "cfg_weight": 0.5,
    }).encode()
    req = urllib.request.Request(
        "http://127.0.0.1:8765/tts",
        data=payload,
        headers={"Content-Type": "application/json"},
    )
    wav_path = OUT / f"line-{idx}.wav"
    mp3_path = OUT / f"line-{idx}.mp3"
    with urllib.request.urlopen(req) as resp:
        wav_path.write_bytes(resp.read())
        dur = resp.headers.get("X-Seconds", "?")
    subprocess.run(
        ["ffmpeg", "-y", "-i", str(wav_path), "-codec:a", "libmp3lame", "-q:a", "2", str(mp3_path)],
        check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
    )
    wav_path.unlink()
    print(f"line-{idx}.mp3 generated ({dur}s)")
PY
```

After generating, inspect each line's exact audio length (`ffprobe -v error -show_entries format=duration -of csv=p=0 apps/web/public/audio/narration/line-*.mp3`) and pad each `secs` entry in `tour.ts` by `+0.7s` so handoffs between Victor and Imanol breathe naturally.

---

## 4. Exporting as a 2-Minute Submission Video (1080p60 MP4)

Because the entire presentation runs deterministically inside `apps/web` (`tour.ts` clock + Three.js canvas + Web Audio master bus), you can both **present it live in the browser** and **export a clean 2-minute video**:

### Option A — In-Browser One-Click Capture (Canvas + Web Audio)
1. Tap the Three.js `<canvas>` stream (`canvas.captureStream(60)`) and route the Web Audio master gain node (`TourAudio` + `NullfunkWasm` `AudioWorklet`) into an `AudioContext.createMediaStreamDestination()`.
2. Combine video + audio tracks into a single `MediaStream` and record with `MediaRecorder` (`video/webm;codecs=vp9,opus`, `12 Mbps`), starting on `startTourFilm()` and auto-stopping when `tour.now >= TOUR_SECS`.
3. Transcode the downloaded `.webm` to a crisp hackathon-ready H.264 `.mp4`:
   ```bash
   ffmpeg -y -i nullfunk-nf01-demo.webm \
     -c:v libx264 -preset slow -crf 18 -pix_fmt yuv420p -r 60 \
     -c:a aac -b:a 192k -movflags +faststart \
     nullfunk-nf01-demo-2min.mp4
   ```

### Option B — Full-Window 1080p60 Capture (Includes HTML Glass Overlays)
Since `CommercialOverlays` and subtitles are crisp DOM layers above the WebGL canvas, recording the 1920x1080 browser viewport via **OBS Studio** (or Chromium `--window-size=1920,1080` + PipeWire audio capture) captures the 3D scene, HTML glass overlays, live Rust synth, and Chatterbox narration in a single pass. Trim cleanly to `00:02:00` with:
```bash
ffmpeg -y -i raw-capture.mkv -t 120 \
  -c:v libx264 -preset slow -crf 18 -pix_fmt yuv420p \
  -c:a aac -b:a 192k -movflags +faststart \
  nullfunk-nf01-demo-2min.mp4
```
