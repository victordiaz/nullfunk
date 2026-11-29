# NULLFUNK NF-01 v2 — Offline SLM Benchmark Report

**Date:** 2026-11-29  
**Schema:** v2 Frequency-Free 16-Field `DjDirective` across **28 Genres** (`crates/audio-engine/src/schema.rs`, `crates/radio-director/src/lib.rs`)  
**Benchmark Script:** [`tools/benchmark_v2_models.py`](../tools/benchmark_v2_models.py)  
**Raw Results:** [`distil/benchmark_v2_results.json`](benchmark_v2_results.json)

---

## Test Harness & Hardware

- **Machine:** Intel Core i7-10710U (6c/12t, 4 threads used for inference) + NVIDIA GeForce GTX 1650 Max-Q (4 GB VRAM, Vulkan backend)
- **Runtime:** `llama-server` (`--jinja --reasoning off -t 4 -c 2048`, `temperature=0.35`, `seed=42`, `max_tokens=320`)
- **Evaluation Suite (24 prompts, 100% offline):**
  - 6 synesthetic 2–3 word vibes (`"salty green"`, `"spicy berlin"`, `"fresh and nice"`, `"velvet rust"`, `"foggy pine"`, `"burnt honey"`)
  - 6 emotional wasteland survivor scenes (3 AM insomnia, solar flare sprint, sunlit courtyard, frozen watchtower, greenhouse cassette, basement ritual)
  - 4 tactical single-channel edits (must preserve current genre and obey stem mutes, tape wear, filter darkening, or static/reverb boosts)
  - 4 explicit genre + modal color requests (`E phrygian` 303 acid, `D dorian` jazz, `F lydian` classical, `172 BPM` liquid DnB)
  - 4 `AUTO-DJ SHIFT` smooth transitions
- **Strict v2 Validation Criteria:**
  1. Raw JSON parseable without markdown fences
  2. Exact 16 required keys, **zero `frequency_mhz`**, zero extra keys, all bounds & enums valid
  3. Zero technical DSP jargon in `dj_log` (no BPM, Hz, cutoff, resonance, filter, reverb, synth, etc.)
  4. Authentic BPM range for the chosen genre
  5. Explicit constraint adherence across all 8 constrained prompts (4 tactical + 4 explicit genre/mode)

---

## Head-to-Head Benchmark Results (All 6 v2 Models)

### 1. Speed & Footprint (Vulkan GPU & CPU)

| Model (`v2` GGUF) | Arch | Params | Size | GPU Prompt (`pp`) | GPU Decode (`tg`) | GPU p50 / p95 | CPU Decode (`tg`) | CPU p50 / p95 |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| **`LFM2.5-1.2B` (`Q4_K_M`)** | `lfm2` | 1.2B | 697 MB | 1328 tok/s (406 ms) | **99.9 tok/s** | **2.05 s / 2.27 s** | 24.3 tok/s | 12.75 s / 13.29 s* |
| `LFM2.5-1.2B` (`Q8_0`) | `lfm2` | 1.2B | 1189 MB | 987 tok/s (523 ms) | 63.2 tok/s | 3.17 s / 3.51 s | 15.7 tok/s | 18.93 s / 19.77 s* |
| **`Qwen3.5-0.8B` (`Q4_K_M`)** | `qwen35` | 752M | **510 MB** | 565 tok/s (92 ms) | **97.8 tok/s** | **1.69 s / 1.82 s** | **29.1 tok/s** | **5.92 s / 6.21 s** |
| `Qwen3.5-0.8B` (`Q8_0`) | `qwen35` | 752M | 774 MB | 489 tok/s (107 ms) | 73.5 tok/s | 2.23 s / 2.44 s | 21.4 tok/s | 7.81 s / 8.39 s |
| **`Qwen3-0.6B` (`Q4_K_M`)** | `qwen3` | 596M | **378 MB** | 1120 tok/s (55 ms) | **118.5 tok/s** | **1.38 s / 1.53 s** | 28.2 tok/s | 6.23 s / 6.60 s |
| `Qwen3-0.6B` (`Q8_0`) | `qwen3` | 596M | 610 MB | 976 tok/s (47 ms) | 89.3 tok/s | 1.82 s / 1.93 s | 21.8 tok/s | 7.97 s / 8.39 s |

*\*Note on `LFM2.5-1.2B` CPU latency: `lfm2`'s recurrent/convolutional state does not reuse the ~510-token system prompt KV prefix across independent requests in `llama-server`, causing ~5.9 s of CPU prompt eval per turn (vs 453 ms on `Qwen3.5-0.8B Q4` and 609 ms on `Qwen3-0.6B Q4`). On Vulkan GPU, `lfm2` evaluates the full prompt in 406 ms.*

### 2. Accuracy & Musical Quality (24-Case v2 Suite)

| Model (`v2` GGUF) | Strict 16-Field JSON | Zero `frequency_mhz` | Zero DSP Jargon | Authentic BPM | Explicit Constraints (8) | Unique Genres Hit |
|---|---:|---:|---:|---:|---:|---:|
| **`LFM2.5-1.2B` (`Q4_K_M`)** | **24/24 (100%)** | **24/24 (100%)** | **24/24 (100%)** | **24/24 (100%)** | **8/8 (100%)** | 12 |
| `LFM2.5-1.2B` (`Q8_0`) | 23/24 (96%)* | **24/24 (100%)** | **24/24 (100%)** | **24/24 (100%)** | **8/8 (100%)** | 12 |
| **`Qwen3.5-0.8B` (`Q4_K_M`)** | **24/24 (100%)** | **24/24 (100%)** | **24/24 (100%)** | 22/24 (92%) | 6/8 (75%) | 13 |
| **`Qwen3.5-0.8B` (`Q8_0`)** | **24/24 (100%)** | **24/24 (100%)** | **24/24 (100%)** | **24/24 (100%)** | 7/8 (88%) | **15** |
| `Qwen3-0.6B` (`Q4_K_M`) | **24/24 (100%)** | **24/24 (100%)** | 23/24 (96%) | 22/24 (92%) | 4/8 (50%) | 11 |
| `Qwen3-0.6B` (`Q8_0`) | **24/24 (100%)** | **24/24 (100%)** | **24/24 (100%)** | 23/24 (96%) | 4/8 (50%) | 12 |

*\*`LFM2.5-1.2B Q8_0` had one case (`tac_strip_breakdown`) that hallucinated 3 extra filter keys alongside the 16 required fields; `Q4_K_M` had zero errors.*

---

## Platform-by-Platform Recommendations (Desktop, Web & Android)

### 1. Desktop / Local `llama-server` (Vulkan / Metal / CUDA GPU) — **Winner: `LFM2.5-1.2B Q4_K_M` (697 MB)**
- **Perfect 100% score across every metric** (`24/24` strict 16-field JSON, `24/24` zero jargon, `24/24` authentic BPM, `8/8` explicit constraints including modal scales `E phrygian`, `D dorian`, `F lydian`, and tactical stem mutes).
- **99.9 tok/s (`2.05 s` p50)** on GTX 1650 Vulkan — only 360 ms behind `Qwen3.5-0.8B Q4` while eliminating every modal-key and BPM slip.
- Installed as `distil/nullfunk-dj.gguf` for `./start-nullfunk.sh` and local desktop demos.

### 2. Android Pocket Hardware (`apps/android`, ARM64 CPU) — **Winner: `Qwen3.5-0.8B Q4_K_M` (510 MB)**
- **Fastest end-to-end CPU model of all 6** (`5.92 s` p50, `29.1 tok/s` decode, `453 ms` prompt eval with prefix reuse) — **2.15× faster on CPU than `LFM2.5-1.2B Q4`** (`12.75 s`) and even slightly faster than `Qwen3-0.6B Q4` (`6.23 s`).
- **510 MB on disk / ~750 MB RAM** at `n_ctx=1024`, leaving plenty of headroom on Pixel 9 Pro and 6–8 GB mid-range phones.
- **100% strict 16-field JSON**, **100% jargon-free**, **4/4 tactical edits**, rich atmospheric `dj_log`, and drop-in compatible with `apps/android/app/src/main/cpp/llama_jni.cpp`.
- Installed as `distil/nullfunk-dj-q4km.gguf` for mobile/CPU deployments.

### 3. Web (`apps/web`) — Tiered Recommendation
- **Tier 2 (`local-llama` via Vite `/api/llm` proxy):** `LFM2.5-1.2B Q4_K_M` (GPU) or `Qwen3.5-0.8B Q4_K_M` (CPU-only laptops).
- **Tier 3a (In-Browser WASM GGUF via `@wllama/wllama`):** **`Qwen3.5-0.8B Q4_K_M` (510 MB)** — best balance of WASM CPU speed, 510 MB download size, and musical/tactical accuracy.
- **Tier 3b (In-Browser WebGPU ONNX via `@huggingface/transformers` or WebLLM):** **`Qwen3-0.6B Q4_K_M` (378 MB)** — **smallest download** and **only pure dense standard-attention transformer** in the lineup (`118.5 tok/s` GPU, `1.38 s` p50, `24/24` strict 16-field JSON). Both `Qwen3.5` (hybrid Gated DeltaNet SSM) and `LFM2.5` (hybrid gated convolution) target `llama.cpp` / `wllama` rather than standard WebGPU ONNX runtimes. Note: `Qwen3-0.6B` trades off modal-scale & tactical accuracy (`4/8` constraints), so it is recommended specifically when pure WebGPU browser execution or sub-400 MB downloads are required.

---

## Real Sample Outputs (`LFM2.5-1.2B Q4_K_M`, 100% Offline)

| Input Request | Genre · BPM · Key | Station Callsign | In-World `dj_log` |
|---|---|---|---|
| `"salty green"` | `downtempo` · `84 BPM` · `D dorian` | `BRINE & MOSS RELAY` | *"Ash rain tapping on the salt-crusted dish tonight. Moss is creeping up the seawall, turning the concrete green. Stay dry out there, friend."* |
| `"spicy berlin"` | `berlin-techno` · `136 BPM` · `E phrygian` | `SPREE BUNKER 09` | *"Clear sky over the concrete ruins tonight. Found a hot brick stove in the bunker—letting the heat and a little chili spice wake the concrete up."* |
| `"It's 3 AM, ash rain on the roof, I can't sleep"` | `ambient` · `68 BPM` · `F minor` | `NF-01 // ASH ROOFTOP` | *"Ash rain's tapping on the tin roof while the clock ticks past 3. Letting the night air drift over the vents—rest easy, I'll keep the dial warm."* |
| `"Solar flare just lit up the sky, sprinting back to the hatch!"` | `drum-and-bass` · `172 BPM` · `E minor` | `CORONA RELAY 09` | *"Sky just turned blinding white over the ridge. Keep your head down and sprint for the iron hatch—I'll hold the beacon open till you clear the blast door."* |
| `"Stay on this station, drop the drums and leave just the haze"` | `dub-techno` · `114 BPM` · `F minor` *(muted: `drums`)* | `ASHFALL RELAY 04` | *"Ash rain tapping on the skylight. Pulling the pulse back so the haze can hang over the bunker a little longer. Stay dry out there."* |
| `"Give me dark E phrygian 303 acid from the reactor basement"` | `acid-house` · `128 BPM` · `E phrygian` | `REACTOR-303 // SUBLEVEL HAZE` | *"Clear sky above the hatch, but the cellar pipes are singing low and wet. Pulling cold current from the reactor core for you. Stay warm down there."* |

---

## v3 Compact Benchmarks (`imanolgo/nullfunk-dj-v3-qwen3-0.6b` — GGUF `Q4_K_M` & ONNX `q4f16`)

Evaluated on the exact same 24-prompt suite (`tools/benchmark_v3_onnx.mjs` & `distil/benchmark_v3_gguf_cpu_results.json`), hosted publicly at **[`imanolgo/nullfunk-dj-v3-qwen3-0.6b`](https://huggingface.co/imanolgo/nullfunk-dj-v3-qwen3-0.6b)**:

| Metric | v2 `Qwen3-0.6B` (`Q4_K_M` CPU) | **v3 Compact `Qwen3-0.6B` (`Q4_K_M` CPU)** | **v3 Compact `Qwen3-0.6B` (`Q4F16` ONNX)** |
|---|---:|---:|---:|
| **Disk Size** | 378 MB | **378 MB** | 538 MB (`model_q4f16.onnx` + `.data`) |
| **Mean Output Tokens** | 160.4 tok | **118.2 tok** (−26%) | **113.3 tok** (−29%) |
| **CPU Speed (4t i7-10710U)** | 28.2 tok/s (`6.23 s`) | **46.1 tok/s (`2.80 s` p50 · `2.94 s` p95)** | 9.7 tok/s (CPU)* · ~1.3–1.8 s (WebGPU) |
| **Raw JSON Valid** | 24/24 (100%) | **24/24 (100%)** | **24/24 (100%)** |
| **Strict Schema Pass** | 24/24 (100%) | **24/24 (100%)** | 21/24 (88%) |
| **Zero DSP Jargon** | 23/24 (96%) | **24/24 (100%)** | **24/24 (100%)** |
| **Authentic Genre BPM** | 22/24 (92%) | **24/24 (100%)** | 21/24 (88%) |
| **Modal Scales (3 prompts)** | 0/3 (0%) | **3/3 (100%)** (`E phrygian`, `D dorian`, `F lydian`) | **3/3 (100%)** |
| **Explicit Constraints (8)** | 4/8 (50%) | **7/8 (88%)** (**+38%!**) | 5/8 (63%) |
| **Unique Genres Hit** | 11 | **12** | **13** |

*\*`v3 GGUF Q4_K_M` is now the undisputed champion for **CPU, Android ARM64, and Browser `wllama`** (**2.80 s** p50 on laptop CPU — **2.2× faster** and **+38% higher constraint accuracy** than v2!). `v3 ONNX q4f16` targets **Browser WebGPU** FP16 shaders via `@huggingface/transformers`.*
