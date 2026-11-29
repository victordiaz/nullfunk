# NULLFUNK NF-01 — 2-Minute Interactive Demo & Video Script

- **Total runtime:** `2:00` (`120.0 s`)
- **Presenters:** Victor (`A`) & Imanol (`B`), holographic avatars beside the NF-01 in `apps/web`
- **Voices:** Cloned on the fly via local offline Chatterbox TTS (`tools/chatterbox_server.py` + `labs/voice-lab/voices/victor.wav` & `imanol.wav`)
- **Structure:** Intro (`0:00–0:04`) -> **The Why** (`0:04–0:27`) -> **The What + Live Demo** (`0:27–1:04`) -> **The How: Stack, Process & Partners** (`1:04–1:51`) -> Outro (`1:51–2:00`)
- **Pacing:** ~2.3 words/sec spoken delivery with 2 dedicated **no-narration live demo windows** (`0:38–0:44` and `0:55–1:04`) so the jury actually hears the Rust audio engine play and morph in real time.

---

## 1. Beat-by-Beat Production Script (`2:00`)

### Intro (`0:00 – 0:04`)

- **Beat `00` (`0:00 – 0:04`, `4.0 s`) · Silence + Power-On SFX**
  - **Camera:** `introMacro` (shallow DOF `2.2`, tight on the NF-01 OLED bezel as power snaps on)
  - **Avatars:** `A: idle`, `B: idle`
  - **Audio:** `audio/sfx/intro-poweron.mp3` (soft relay click + tube warm-up), music `off`
  - **Overlay (`intro`):** `NULLFUNK NF-01` · `Team techno-oligarchs · BIG BERLIN HACK 2026`

---

### Act I — The Why (`0:04 – 0:27`)

- **Beat `01` (`0:04 – 0:15`, `11.0 s`) · Victor (`A`)**
  > "Hi, I'm Victor. Imagine all the satellites and broadcast towers are gone, and this weathered box is the last radio left. This is NULLFUNK NF-01."
  - **Camera:** `heroGlide` (smooth slider reveal of the full radio and both holograms, DOF `1.0`)
  - **Avatars:** `A: open`, `B: listen` (`present: 'A'`)
  - **Audio:** `audio/narration/line-01.mp3`, subtle ambient radio bed fading in
  - **Overlay (`why`):** `THE WHY` · `100% offline post-apocalyptic radio-synth`

- **Beat `02` (`0:15 – 0:27`, `12.0 s`) · Imanol (`B`)**
  > "I'm Imanol. Cloud music models stop working the second you lose signal, and asking a local model to write raw MIDI is slow. So we split the job."
  - **Camera:** `imanolMedium` (DOF `1.7`)
  - **Avatars:** `A: agree`, `B: passionate` (`present: 'B'`)
  - **Audio:** `audio/narration/line-02.mp3`, low music bed
  - **Overlay (`why-thesis`):** `ARCHITECTURE SPLIT` · `Tiny DJ SLM (~100 tokens) -> Deterministic Rust DSP`

---

### Act II — The What + Live Demo (`0:27 – 1:04`)

- **Beat `03` (`0:27 – 0:38`, `11.0 s`) · Victor (`A`)**
  > "A pure Rust audio engine generates endless music across twenty-eight genres right on the device. Turn the dial, and every station is synthesized live."
  - **Camera:** `dialMacro` (tight on the chrome TUNE knob rotating with detent clicks, DOF `2.1`)
  - **Avatars:** `A: rightOpen`, `B: listen` (`present: 'A'`)
  - **Audio:** `audio/narration/line-03.mp3` + `audio/sfx/dial-tune.mp3`
  - **Overlay (`demo-dial`):** `28 GENRES · LIVE RUST SYNTH` · `Zero pre-recorded loops · 708 KB WebAssembly`

- **Beat `04` (`0:38 – 0:44`, `6.0 s`) · LIVE DEMO WINDOW 1 (No Narration)**
  - **Action:** Unmute the live `NullfunkWasm` `AudioWorklet` synth at full volume. Auto-step presets: `Berlin Techno (132 BPM)` (2s) -> `Acid House 303 (126 BPM)` (2s) -> `Smoke Jazz (116 BPM)` (2s). OLED flips from `Wireframe` to `Spectrum`.
  - **Camera:** `displayMacro` (tight on the glowing OLED screen and backlit keys 1-6, DOF `1.8`)
  - **Avatars:** `A: listen`, `B: agree`
  - **Overlay (`demo-live-dial`):**
    - Top badge: `LIVE DEMO · 100% PROCEDURAL AUDIO`
    - Step caption updates in sync with preset switches:
      - `0:38`: `Preset 1: Berlin Techno · 132 BPM · ZDF Ladder + 909 Kit`
      - `0:40`: `Preset 2: Acid House · 126 BPM · 303 Resonant Sweep`
      - `0:42`: `Preset 5: Smoke Jazz · 116 BPM · SoundFont2 Rhodes + Walking Bass`

- **Beat `05` (`0:44 – 0:55`, `11.0 s`) · Imanol (`B`)**
  > "You can also type a scene or a feeling. Watch what happens when we type orange dust drifting across the dry basin."
  - **Camera:** `displayMacro` easing toward `imanolMedium` (DOF `1.7`)
  - **Avatars:** `A: listen`, `B: raised` (`present: 'B'`)
  - **Audio:** `audio/narration/line-04.mp3` + `audio/sfx/holo-chime.mp3`, live synth ducks to `-12 dB` bed
  - **Overlay (`demo-prompt`):**
    - Prompt bar types out live: `> orange dust drifting across the dry basin`
    - Status beacon pulses: `SLM THINKING (LOCAL OFFLINE)...`

- **Beat `06` (`0:55 – 1:04`, `9.0 s`) · LIVE DEMO WINDOW 2 (No Narration)**
  - **Action:** Live synth swells back up using the exact curated SLM input/output pair from `assets/demo-presets/06_eastern_maqam_downtempo.json` (`wasmAudio.applyDirectiveJson(...)`). The `DjDirective` JSON streams onto the glass overlay (`DESERT RELAY // MAQAM BAYATI`, `downtempo`, `92 BPM`, microtonal `D maqam bayati`, `filter_cutoff: 7200.0`, `tape_wear: 0.28`, `delay_mix: 0.44`, `reverb_mix: 0.54`), and the OLED switches to `OP-1 Rig` dual spinning tape reels.
  - **Camera:** `chassisSweep` (slow glide across OLED, knobs, and grille, DOF `1.8`)
  - **Avatars:** `A: agree`, `B: open`
  - **Overlay (`json`):**
    - Animated `DjDirective` JSON card from `assets/demo-presets/06_eastern_maqam_downtempo.json`
    - DJ Log: `"Quarter-tone signal drifting across the dry basin. Tuning microtonal Maqam Bayati at 92 BPM with warm tape delay."`

---

### Act III — The How: Stack, Process & Partners (`1:04 – 1:51`)

- **Beat `07` (`1:04 – 1:16`, `12.0 s`) · Victor (`A`)**
  > "Under the hood, one safe Rust codebase with zero unsafe code compiles to WebAssembly for this 3D studio, to a desktop app, and to a native Android library."
  - **Camera:** `victorMedium` (DOF `1.6`)
  - **Avatars:** `A: chat`, `B: agree` (`present: 'A'`)
  - **Audio:** `audio/narration/line-07.mp3`, live downtempo synth tucked as soft bed
  - **Overlay (`stack`):**
    - `ONE SAFE RUST WORKSPACE (#![forbid(unsafe_code)])`
    - `crates/audio-engine + crates/radio-director ->`
    - `708 KB WASM (Three.js / R3F)` · `Desktop GUI + MCP` · `Android arm64 JNI (16 KB aligned)`

- **Beat `08` (`1:16 – 1:29`, `13.0 s`) · Imanol (`B`)**
  > "We built the whole project using Google DeepMind models and the Antigravity agent. Gemini also generated our training set, which we distilled with Distil Labs into a 378 megabyte offline DJ."
  - **Camera:** `imanolMedium` (DOF `1.6`)
  - **Avatars:** `A: listen`, `B: passionate` (`present: 'B'`)
  - **Audio:** `audio/narration/line-08.mp3`, soft bed
  - **Overlay (`partners-ai`):**
    - `GOOGLE DEEPMIND` — Built end-to-end with Gemini models & Antigravity agent + 3,500-row teacher dataset
    - `DISTIL LABS` — Distilled `Qwen3-0.6B v3` (378 MB GGUF, `2.8s` CPU, 100% strict JSON) & `LFM2.5-1.2B` (`2.05s` GPU)

- **Beat `09` (`1:29 – 1:42`, `13.0 s`) · Victor (`A`)**
  > "Tavily grounded our twenty-eight genres and microtonal scales with live music theory research, and Aikido audited our code and dependencies for security."
  - **Camera:** `twoShotCalm` (wide balanced two-shot of Victor & Imanol with the NF-01 centered, DOF `1.1`)
  - **Avatars:** `A: open`, `B: agree`
  - **Audio:** `audio/narration/line-07.mp3` + `audio/sfx/holo-chime.mp3`, soft bed
  - **Overlay (`partners`):**
    - `GOOGLE DEEPMIND` — Built with Gemini & Antigravity + 3,500-row teacher set
    - `DISTIL LABS` — Offline 378 MB `Qwen3-0.6B v3` & `LFM2.5-1.2B` SLMs
    - `TAVILY` — Music theory, modal & microtonal scale research
    - `AIKIDO` — SAST, dependency CVE scan & secret hygiene

- **Beat `10` (`1:42 – 1:51`, `9.0 s`) · Imanol (`B`)**
  > "Put it in airplane mode on a laptop, a browser, or an Android phone in your pocket, and it keeps playing."
  - **Camera:** `heroLow` (heroic low-angle silhouette of the NF-01, DOF `1.5`)
  - **Avatars:** `A: agree`, `B: open` (`present: 'B'`)
  - **Audio:** `audio/narration/line-10.mp3`, synth starts gently swelling
  - **Overlay (`targets`):** `100% AIRPLANE MODE` · `Web 3D (WASM + WebGPU) · Android Pixel (llama.cpp) · Desktop`

---

### Outro (`1:51 – 2:00`)

- **Beat `11` (`1:51 – 1:56`, `5.0 s`) · Victor (`A`)**
  > "The airwaves are dead. The radio plays on. Thanks for listening."
  - **Camera:** `pullbackWide` (slow wide pullback revealing the studio floor, DOF `0.9`)
  - **Avatars:** `A: wave`, `B: wave`
  - **Audio:** `audio/narration/line-11.mp3`, music `swell`
  - **Overlay (`outro`):** `NULLFUNK NF-01` · `Team techno-oligarchs`

- **Beat `12` (`1:56 – 2:00`, `4.0 s`) · Hold & Fade**
  - **Camera:** `outroHold` (DOF `1.2`)
  - **Avatars:** `A: idle`, `B: idle`
  - **Audio:** `audio/sfx/outro-resolve.mp3`, music `fade`
  - **Overlay (`outro`):** `The airwaves are dead. The radio plays on.` · `github.com/victordiaz/nullfunk`

---

## 2. Drop-In Timeline Data (`apps/web/src/film/tour.ts`)

This exact array maps directly to `apps/web/src/film/tour.ts` (adding an optional `demoCue` field for triggering live `NullfunkWasm` preset switches and unmuting during the two demo windows):

```ts
export type DemoCue =
  | 'dial-sweep'      // unmute live WASM synth, cycle Berlin Techno -> Acid 303 -> Smoke Jazz
  | 'prompt-preset'   // display "> orange dust drifting across the dry basin" prompt typing & thinking beacon
  | 'apply-preset';   // unmute live WASM synth, apply assets/demo-presets/06_eastern_maqam_downtempo.json + OP-1 Rig

export const DEMO_SCRIPT_2MIN = [
  { id: '00', speaker: 'none', text: '', secs: 4.0, A: 'idle', B: 'idle', cam: 'introMacro', sfx: 'audio/sfx/intro-poweron.mp3', overlay: 'intro', music: 'off', bokeh: 2.2 },
  { id: '01', speaker: 'A', text: "Hi, I'm Victor. Imagine all the satellites and broadcast towers are gone, and this weathered box is the last radio left. This is NULLFUNK NF-01.", secs: 11.0, A: 'open', B: 'listen', present: 'A', cam: 'heroGlide', audio: 'audio/narration/line-01.mp3', overlay: 'why', music: 'off', bokeh: 1.0 },
  { id: '02', speaker: 'B', text: "I'm Imanol. Cloud music models stop working the second you lose signal, and asking a local model to write raw MIDI is slow. So we split the job.", secs: 12.0, A: 'agree', B: 'passionate', present: 'B', cam: 'imanolMedium', audio: 'audio/narration/line-02.mp3', overlay: 'why-thesis', music: 'bed', bokeh: 1.7 },
  { id: '03', speaker: 'A', text: 'A pure Rust audio engine generates endless music across twenty-eight genres right on the device. Turn the dial, and every station is synthesized live.', secs: 11.0, A: 'rightOpen', B: 'listen', present: 'A', cam: 'dialMacro', audio: 'audio/narration/line-03.mp3', sfx: 'audio/sfx/dial-tune.mp3', overlay: 'demo-dial', music: 'bed', bokeh: 2.1 },
  { id: 'demo1', speaker: 'none', text: '', secs: 6.0, A: 'listen', B: 'agree', cam: 'displayMacro', overlay: 'demo-live-dial', demoCue: 'dial-sweep', music: 'off', bokeh: 1.8 },
  { id: '04', speaker: 'B', text: 'You can also type a scene or a feeling. Watch what happens when we type orange dust drifting across the dry basin.', secs: 11.0, A: 'listen', B: 'raised', present: 'B', cam: 'displayMacro', audio: 'audio/narration/line-04.mp3', sfx: 'audio/sfx/holo-chime.mp3', overlay: 'demo-prompt', demoCue: 'prompt-preset', music: 'bed', bokeh: 1.7 },
  { id: 'demo2', speaker: 'none', text: '', secs: 9.0, A: 'agree', B: 'open', cam: 'chassisSweep', overlay: 'json', demoCue: 'apply-preset', music: 'off', bokeh: 1.8 },
  { id: '07', speaker: 'A', text: 'Under the hood, one safe Rust codebase with zero unsafe code compiles to WebAssembly for this 3D studio, to a desktop app, and to a native Android library.', secs: 12.0, A: 'chat', B: 'agree', present: 'A', cam: 'victorMedium', audio: 'audio/narration/line-07.mp3', overlay: 'stack', music: 'bed', bokeh: 1.6 },
  { id: '08', speaker: 'B', text: 'We built the whole project using Google DeepMind models and the Antigravity agent. Gemini also generated our training set, which we distilled with Distil Labs into a 378 megabyte offline DJ.', secs: 13.0, A: 'listen', B: 'passionate', present: 'B', cam: 'imanolMedium', audio: 'audio/narration/line-08.mp3', overlay: 'partners-ai', music: 'bed', bokeh: 1.6 },
  { id: '07', speaker: 'A', text: 'Tavily grounded our twenty-eight genres and microtonal scales with live music theory research, and Aikido audited our code and dependencies for security.', secs: 13.0, A: 'open', B: 'agree', cam: 'twoShotCalm', audio: 'audio/narration/line-07.mp3', sfx: 'audio/sfx/holo-chime.mp3', overlay: 'partners', music: 'bed', bokeh: 1.1 },
  { id: '10', speaker: 'B', text: 'Put it in airplane mode on a laptop, a browser, or an Android phone in your pocket, and it keeps playing.', secs: 9.0, A: 'agree', B: 'open', present: 'B', cam: 'heroLow', audio: 'audio/narration/line-10.mp3', overlay: 'targets', music: 'bed', bokeh: 1.5 },
  { id: '11', speaker: 'A', text: 'The airwaves are dead. The radio plays on. Thanks for listening.', secs: 5.0, A: 'wave', B: 'wave', cam: 'pullbackWide', audio: 'audio/narration/line-11.mp3', overlay: 'outro', music: 'swell', bokeh: 0.9 },
  { id: '12', speaker: 'none', text: '', secs: 4.0, A: 'idle', B: 'idle', cam: 'outroHold', sfx: 'audio/sfx/outro-resolve.mp3', overlay: 'outro', music: 'fade', bokeh: 1.2 },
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
    ("04", "clip:imanol.wav", "You can also type a scene or a feeling. Watch what happens when we type orange dust drifting across the dry basin."),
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
