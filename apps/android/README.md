# NULLFUNK NF-01 — Offline Android App (`apps/android`)

The physical pocket-device build of **NULLFUNK NF-01** for Android 10+ (`arm64-v8a`, tested on Pixel 9 Pro / Tensor G4).

- **Audio + Director Core:** `crates/nullfunk-android` (`libnullfunk_android.so`) — pure-Rust `nullfunk-audio-engine` (28 genres, Radio DSP, optional `TimGM6mb.sf2` SoundFont) + `nullfunk-radio-director` (`WorldState`, `ShowScheduler`, canonical prompt builder, and deterministic offline fallback).
- **On-Device SLM (Optional):** `app/src/main/cpp/` (`libllama_android.so`) — `llama.cpp` (`b12835+`) compiled with `-O3 -march=armv8.2-a+dotprod+fp16` running the Distil Labs fine-tuned `Qwen3.5-0.8B` GGUF locally.
- **Shared OLED Screen & Faceplate:** `packages/screen/dist-faceplate/` served 100% offline inside a hardware-accelerated `WebView` via `WebViewAssetLoader` (`https://appassets.androidplatform.net/assets/screen/index.html`) — pixel-for-pixel identical to the OLED screen in `apps/web`, with live `NullfunkAndroid.getModelState()` telemetry (`loading` / `thinking` / `generating` / `applying` / `ready` / `fallback`).

| Landscape `Mono Wave` & On-Device `0.6B` | Slide-Up `SYNTH` Overlay & 28-Genre Rack |
|---|---|
| <img src="../../assets/screenshots/android-landscape-wave.png" alt="Android Landscape — Mono Wave" width="440" /> | <img src="../../assets/screenshots/android-landscape-synth.png" alt="Android Landscape — Synth Overlay" width="440" /> |

---

## Prerequisites

- Rust toolchain + `rustup target add aarch64-linux-android`
- Android SDK (API 35), Android NDK `27.2.12479018`, CMake `3.22.1`, Gradle `8.11+`
- Local checkout of `llama.cpp` (`b12835` or newer for `Qwen3.5` support)
- Node.js / pnpm (only needed when rebuilding `packages/screen`)

---

## 1. Build the Rust JNI Library (`crates/nullfunk-android`)

From the repository root:

```bash
CC_BIN="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android29-clang"

RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384" \
  CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$CC_BIN" \
  CC_aarch64_linux_android="$CC_BIN" \
  cargo build --release -p nullfunk-android --target aarch64-linux-android

mkdir -p apps/android/app/src/main/jniLibs/arm64-v8a
cp target/aarch64-linux-android/release/libnullfunk_android.so \
   apps/android/app/src/main/jniLibs/arm64-v8a/
```

*(Optional)* Bundle the GM SoundFont for acoustic instruments by copying `TimGM6mb.sf2` into `apps/android/app/src/main/assets/TimGM6mb.sf2`. If absent, the engine runs cleanly on pure procedural synthesis.

---

## 2. Sync the Shared OLED Faceplate Bundle

Whenever `packages/screen` changes, rebuild and copy the faceplate bundle into Android assets:

```bash
(cd packages/screen && npm run build:faceplate)
rm -rf apps/android/app/src/main/assets/screen
mkdir -p apps/android/app/src/main/assets/screen
cp -r packages/screen/dist-faceplate/. apps/android/app/src/main/assets/screen/
```

---

## 3. Build & Install the APK

```bash
cd apps/android
# Builds cleanly with or without LLAMA_CPP_DIR (set LLAMA_CPP_DIR=/path/to/llama.cpp to bundle libllama_android.so)
gradle assembleDebug

# Install on Pixel 9 Pro / Android 10+ device
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

All native `.so` libraries use 16 KB ELF page alignment (`-Wl,-z,max-page-size=16384`, `-DANDROID_SUPPORT_FLEXIBLE_PAGE_SIZES=ON`, `useLegacyPackaging = false`) for Android 15/16 compatibility.

---

## 4. Push the On-Device GGUF Model (Optional)

The app works immediately with zero model files via `nullfunk-radio-director`'s offline fallback. To enable on-device `Qwen3.5-0.8B` steering, push a GGUF file (auto-detected on launch) or tap the top-right status pill to pick a `.gguf` via Android's file picker:

```bash
# Download the 378 MB v3 compact GGUF from Hugging Face Hub:
./distil/download_models.sh gguf

adb shell mkdir -p /sdcard/Android/data/ai.technooligarchs.nullfunk/files
adb push distil/nullfunk-dj-v3-qwen3-0.6b-q4.gguf \
  /sdcard/Android/data/ai.technooligarchs.nullfunk/files/nullfunk-dj-v3-qwen3-0.6b-q4.gguf
```

Auto-loaded filenames checked in app external files dir, internal files dir, and `/sdcard/Download/` (recommended on Android ARM64 CPU: **`Qwen3-0.6B v3 Compact Q4_K_M`**, 378 MB, `2.80 s` p50 at `46.1 tok/s` CPU, 100% strict JSON; hosted at [`imanolgo/nullfunk-dj-v3-qwen3-0.6b`](https://huggingface.co/imanolgo/nullfunk-dj-v3-qwen3-0.6b)):
- `nullfunk-dj-v3-qwen3-0.6b-q4.gguf` *(recommended for Android ARM64)*
- `nullfunk-dj-v2-qwen3.5-0.8b-q4.gguf`
- `nullfunk-dj-v2-qwen3-0.6b-q4.gguf`
- `nullfunk-dj-v2-lfm2.5-1.2b-q4.gguf`
- `nullfunk-dj.gguf` / `nullfunk-dj-q4km.gguf`
- `nullfunk-dj-v1-0.8b.gguf` / `nullfunk-dj-v1-0.8b-q4.gguf` *(legacy fallback)*
