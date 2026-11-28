# NULLFUNK NF-01 — Android App (`labs/android-app`)

**Date:** 2026-11-28
**Target:** Android 10+ (`arm64-v8a`, tested for Pixel 9 Pro)
**Stack:** Kotlin · Android `AudioTrack` · Rust JNI (`labs/audio-engine`, `libnullfunk_android.so`) · `llama.cpp` b12835 C++ JNI (`libllama_android.so`) · Distil Labs `Qwen3.5-0.8B` GGUF

A 100% offline Android app that embeds both the **NULLFUNK NF-01 Rust audio engine** (`labs/audio-engine`) and **`llama.cpp`** on-device. Type a mood or synesthetic prompt (e.g. `"salty green"`, `"spicy berlin"`, `"3 AM ash rain"`), the local `0.8B` Distil model emits a validated 17-field `DjDirective` JSON, and the Rust DSP engine morphs the live audio stream in real time.

<img src="assets/pixel9pro-screenshot.png" alt="NULLFUNK NF-01 running on Pixel 9 Pro" width="320" />

---

## Architecture

```mermaid
flowchart LR
  UI["MainActivity (Kotlin)<br/>Prompt + Macro Sliders"] -->|"nativeGenerate()"| L["libllama_android.so<br/>llama.cpp b12835 (arm64-v8a)<br/>Qwen3.5-0.8B Q8_0 (774 MB)"]
  L -->|"Raw 17-field DjDirective JSON"| R["libnullfunk_android.so<br/>labs/audio-engine (Rust)<br/>SessionState + DjDirective"]
  R -->|"nativeRenderPcm(FloatArray)"| AT["Android AudioTrack<br/>44.1 kHz Stereo PCM Float"]
```

---

## Install & Test on Pixel 9 Pro

1. **Install the APK:**
   ```bash
   adb install -r nullfunk-nf01-debug.apk
   ```
2. **Push the distilled `0.8B` GGUF model** (auto-detected on launch, or pick it via `LOAD .GGUF`):
   ```bash
   adb push distil/nullfunk-dj-v1-0.8b.gguf /sdcard/Android/data/ai.technooligarchs.nullfunk/files/nullfunk-dj-v1-0.8b.gguf
   ```
3. Launch **NULLFUNK NF-01** on the phone:
   - Status pill turns green (`0.8B READY`).
   - Tap **PLAY** to hear the live Rust audio engine.
   - Tap **`salty green`**, **`spicy berlin`**, or type any prompt and tap **SEND**.

---

## Building from Source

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
LLAMA_CPP_DIR=/path/to/llama.cpp ./gradlew assembleDebug
# Output: app/build/outputs/apk/debug/app-debug.apk
```
