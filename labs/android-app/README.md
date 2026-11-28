# NULLFUNK NF-01 — Offline Android App (`labs/android-app`)

**Date:** 2026-11-28
**Target:** Android 10+ (`arm64-v8a`, tested on Google Pixel 9 Pro / Tensor G4)
**Stack:** Kotlin · Android `AudioTrack` · Rust JNI (`labs/audio-engine`, `libnullfunk_android.so`) · `llama.cpp` b12835 C++ JNI (`libllama_android.so`) · Distil Labs `Qwen3.5-0.8B` GGUF

A 100% offline Android app that embeds both the **NULLFUNK NF-01 Rust audio engine** (`labs/audio-engine`) and **`llama.cpp`** on-device. Type a mood or synesthetic prompt (e.g. `"salty green"`, `"spicy berlin"`, `"3 AM ash rain"`), the local `0.8B` Distil model emits a validated 17-field `DjDirective` JSON, and the Rust DSP engine morphs the live audio stream in real time through Android `AudioTrack`.

<img src="assets/pixel9pro-screenshot.png" alt="NULLFUNK NF-01 running on Pixel 9 Pro" width="320" />

*Live test on Pixel 9 Pro running `Qwen3.5-0.8B` (`Q4_K_M`, 510 MB) and the Rust audio engine offline.*

---

## Contents

- [Architecture](#architecture)
- [What we did (timeline)](#what-we-did-timeline)
- [Native bridges](#native-bridges)
- [Model and Pixel 9 Pro benchmarks](#model-and-pixel-9-pro-benchmarks)
- [16 KB page-size alignment](#16-kb-page-size-alignment)
- [Install and test on Pixel 9 Pro](#install-and-test-on-pixel-9-pro)
- [Build from source](#build-from-source)
- [Folder layout](#folder-layout)
- [Known issues and next steps](#known-issues-and-next-steps)

---

## Architecture

```mermaid
flowchart LR
  UI["MainActivity (Kotlin)<br/>Prompt · Presets · 4 DSP Sliders"] -->|"nativeGenerate()"| L["libllama_android.so<br/>llama.cpp b12835 (arm64-v8a)<br/>Qwen3.5-0.8B Q4_K_M / Q8_0"]
  L -->|"Raw 17-field DjDirective JSON"| R["libnullfunk_android.so<br/>labs/audio-engine (Rust)<br/>LiveEngine + DjDirective"]
  R -->|"nativeRenderPcm(FloatArray)"| AT["Android AudioTrack<br/>44.1 kHz Stereo PCM Float"]
```

```mermaid
sequenceDiagram
  participant U as User (Pixel 9 Pro)
  participant K as MainActivity (Kotlin)
  participant L as libllama_android.so (llama.cpp)
  participant R as libnullfunk_android.so (Rust DSP)
  participant A as AudioTrack Thread (44.1 kHz)

  U->>K: Tap "spicy berlin" / SEND
  K->>L: nativeGenerate(DJ_SYSTEM_PROMPT, "State: ... Request: spicy berlin")
  Note over L: ChatML + <think>\n\n</think>\n (thinking disabled)<br/>Stops on closing '}' or EOG
  L-->>K: Raw 17-field DjDirective JSON
  K->>R: nativeApplyDirective(json)
  Note over R: DjDirective::parse_and_validate() + clamped()
  R-->>K: Updated RadioSnapshot JSON
  K-->>U: Update OLED station readout & DJ log
  loop Every 512 frames (~11.6 ms)
    A->>R: nativeRenderPcm(pcmFloatArray)
    R-->>A: Stereo f32 audio (synth + drums + radio DSP)
  end
```

---

## What we did (timeline)

1. **Made `labs/audio-engine` Android-ready:** added a `desktop` default feature in `labs/audio-engine/Cargo.toml` gating `cpal`, `eframe`, `midir`, `reqwest`, `tokio`, `clap`, and `dotenvy`, plus `src/lib.rs`, `LiveEngine::start_with_sample_rate`, and `LiveEngine::render_stereo_buffer`. Desktop builds and all 37 unit tests remain unchanged.
2. **Built the Rust JNI bridge (`rust/`):** created `nullfunk-android` (`cdylib`), verified `DjDirective` parsing and non-silent stereo PCM rendering with `cargo test`, and cross-compiled `libnullfunk_android.so` for `aarch64-linux-android` via Android NDK 27.
3. **Built the `llama.cpp` C++ JNI bridge (`app/src/main/cpp/`):** linked `llama.cpp` (`b12835`, which supports the `Qwen3.5` hybrid SSM/attention architecture) statically into `libllama_android.so`, using Qwen3.5's no-thinking prefix (`<think>\n\n</think>\n`) and brace-depth early stop.
4. **Built the Kotlin UI (`MainActivity.kt` + `AudioBridge.kt`):** minimal dark NF-01 faceplate with station readout, live DJ log, `PLAY`/`STOP`, `.gguf` auto-loader + Android document picker, 4 quick-test chips, and 4 real-time DSP sliders (`ENERGY`, `STATIC`, `TAPE`, `RAIN`).
5. **Installed on Pixel 9 Pro & fixed two device issues:**
   - **16 KB page-size warning (Android 15/16):** added `-Wl,-z,max-page-size=16384` to both Rust (`RUSTFLAGS`) and CMake, enabled `-DANDROID_SUPPORT_FLEXIBLE_PAGE_SIZES=ON`, and set `useLegacyPackaging = false`. Verified all three `.so` libraries with `llvm-readelf -l` (`0x4000`) and `zipalign -c -P 16`.
   - **Slow CPU inference:** switched CMake from `Debug` (`-O0`) to `Release` (`-O3 -march=armv8.2-a+dotprod+fp16`) and tuned `n_threads = 4` for Tensor G4's 4 performance cores (1× Cortex-X4 + 3× Cortex-A720).
6. **Tested end-to-end on Pixel 9 Pro:** loaded the `Q4_K_M` model (510 MB) in ~1.2–4.0 s, generated a valid `DjDirective` for `"spicy berlin"` on-device, and played the live Rust audio engine through `AudioTrack`.

---

## Native bridges

### Rust Audio Engine (`libnullfunk_android.so`, ~860 KB)

| JNI Function | Purpose |
|---|---|
| `nativeInit(sampleRate)` | Initializes headless `LiveEngine` (`SessionState::new(sample_rate)`) |
| `nativeSetPlaying(playing)` | Starts or stops live playback |
| `nativeRenderPcm(outBuffer)` | Renders interleaved stereo `f32` samples for `AudioTrack` |
| `nativeApplyDirective(json)` | Validates, clamps, and applies a `DjDirective`, returning `RadioSnapshot` JSON |
| `nativeGetSnapshot()` | Returns current `RadioSnapshot` JSON |
| `nativeSetMacro(name, value)` | Updates `energy`, `radio_static`, `tape_wear`, `rain`, `reverb`, `delay`, or `cutoff` |

### On-Device LLM (`libllama_android.so`, ~6.0 MB)

| JNI Function | Purpose |
|---|---|
| `nativeLoadModel(path)` | Loads a `.gguf` model and allocates a 1024-token context (4 threads) |
| `nativeGenerate(sys, user, maxTokens)` | Runs Qwen3.5 ChatML with thinking disabled, temperature `0.35`, stopping on closing `}` or EOG |
| `nativeUnload()` | Frees `llama_context` and `llama_model` |

---

## Model and Pixel 9 Pro benchmarks

Trained via Distil Labs on 1,500 `gemini-4-neon` samples (`Qwen3.5-0.8B`, 3 epochs, **89.30%** LLM-as-a-Judge / **92.93%** reference-free vs 23.53% untrained base):

| Quantization | File size | Pixel 9 Pro load time | Notes |
|---|---|---|---|
| `Q8_0` (`nullfunk-dj-v1-0.8b.gguf`) | 774 MB | ~1.6 s | Highest fidelity for `<1B` models |
| `Q4_K_M` (`nullfunk-dj-v1-0.8b-q4.gguf`) | 510 MB | ~1.2–4.0 s | 34% smaller; verified live on Pixel 9 Pro |

**Sample on-device output (`"spicy berlin"`, `Q4_K_M` on Pixel 9 Pro):**
- **Station:** `NF-01 // SPREE 94.2` (`94.2 MHz · berlin-techno · 132 BPM · F minor`)
- **DJ Log:** *"Ash rain tapping on the tin roof tonight. Dialing down to the edge of the band for something sharp and burning through the damp. Keep your boots dry out there."*
- **Timing (CPU-only, cold KV cache):** prompt eval (608 tokens) ~11 s; token generation ~3–8 tok/s (~50–60 s total for ~160 tokens).

---

## 16 KB page-size alignment

Android 15+ devices like Pixel 9 Pro check that all native `.so` libraries have `0x4000` (16 KB) ELF `LOAD` segment alignment and are stored uncompressed & 16 KB zip-aligned in the APK:

- **Rust:** `RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"`
- **CMake:** `target_link_options(llama_android PRIVATE "-Wl,-z,max-page-size=16384")` + `-DANDROID_SUPPORT_FLEXIBLE_PAGE_SIZES=ON`
- **Gradle:** `packaging { jniLibs { useLegacyPackaging = false } }`

---

## Install and test on Pixel 9 Pro

1. **Install the APK:**
   ```bash
   adb install -r nullfunk-nf01-debug.apk
   ```
2. **Push the distilled `0.8B` GGUF model** (auto-detected on launch, or pick any `.gguf` via `LOAD .GGUF`):
   ```bash
   adb shell mkdir -p /sdcard/Android/data/ai.technooligarchs.nullfunk/files
   adb push distil/nullfunk-dj-v1-0.8b-q4.gguf \
     /sdcard/Android/data/ai.technooligarchs.nullfunk/files/nullfunk-dj-v1-0.8b.gguf
   ```
3. Launch **NULLFUNK NF-01**:
   - Wait for the pill to turn green (`0.8B READY`).
   - Tap **PLAY** to hear the live Rust audio engine.
   - Tap **`salty green`**, **`spicy berlin`**, **`3 AM ash rain`**, or type any prompt and tap **SEND**.

---

## Build from source

Requirements: Rust + `rustup target add aarch64-linux-android`, Android SDK (API 35), NDK `27.2.12479018`, CMake `3.22.1`, Gradle `8.11+`, and a checkout of `llama.cpp` (`b12835` or newer for `Qwen3.5` support).

```bash
# 1. Build Rust audio engine JNI library (arm64-v8a, 16 KB page-size aligned)
cd labs/android-app/rust
CC_BIN="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android29-clang"
RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384" \
  CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$CC_BIN" CC_aarch64_linux_android="$CC_BIN" \
  cargo build --release --target aarch64-linux-android
mkdir -p ../app/src/main/jniLibs/arm64-v8a
cp target/aarch64-linux-android/release/libnullfunk_android.so ../app/src/main/jniLibs/arm64-v8a/

# 2. Build llama.cpp JNI + Android debug APK
cd ..
LLAMA_CPP_DIR=/path/to/llama.cpp gradle assembleDebug
# Output: app/build/outputs/apk/debug/app-debug.apk
```

---

## Folder layout

```
labs/android-app/
├── README.md
├── assets/
│   └── pixel9pro-screenshot.png      # Live Pixel 9 Pro screenshot
├── rust/
│   ├── Cargo.toml                    # cdylib wrapping labs/audio-engine (default-features = false)
│   └── src/lib.rs                    # JNI bridge + unit test
├── app/
│   ├── build.gradle.kts              # NDK 27, CMake Release (-O3 + armv8.2-a+dotprod+fp16), 16 KB alignment
│   └── src/main/
│       ├── AndroidManifest.xml
│       ├── cpp/
│       │   ├── CMakeLists.txt        # Static link against llama.cpp
│       │   └── llama_jni.cpp         # On-device Qwen3.5 inference JNI
│       └── java/ai/technooligarchs/nullfunk/
│           ├── AudioBridge.kt        # AudioTrack 44.1 kHz stereo float loop
│           ├── LlamaBridge.kt        # JNI declarations
│           └── MainActivity.kt       # Minimal dark NF-01 UI
├── build.gradle.kts
├── settings.gradle.kts
└── gradle.properties
```

---

## Known issues and next steps

- **System prompt KV caching:** currently `llama_memory_clear` resets the full context on every prompt, re-evaluating the ~580-token `DJ_SYSTEM_PROMPT` (~11 s on CPU). Keeping the system prompt prefix in KV cache will cut prompt latency to <1 s.
- **Vulkan GPU offload:** enabling `GGML_VULKAN=ON` in CMake will offload inference to the Pixel 9 Pro GPU for much faster token generation.
- **Streaming DJ log:** currently the UI updates once the full JSON completes; streaming tokens into the OLED readout makes waiting feel instant.
- **No model weights in git:** `.gguf`, `.apk`, and `.so` files are gitignored.
