# Weekend Execution Plan — NULLFUNK NF-01 (BIG BERLIN HACK)

**Project:** **NULLFUNK NF-01** (*"The airwaves are dead. The radio plays on."*)  
**Team:** `techno-oligarchs` (2 members)  
**Hard Deadline:** **Sunday, Nov 29, 2026 — 14:00 CET** (Competition Opt-In & Project Submission)  
**Live Demos:** Sunday 15:30 CET · **Awards:** 16:30 CET

---

## Winning Strategy

1. **Nail the Main Track (*Distil Labs — Going Offline*, €2,500 + Finalist slot for €10,000):**
   - High-signal, ultra-fast bounded task: natural-language listener prompt or `AUTO-DJ SHIFT` → ~150-token strict `DjDirective` JSON steering an **endless procedural Rust audio engine**.
   - Show hard numbers: Student (`Qwen3.5-0.8B` ~520 MB & `Qwen3.5-2B` ~1.2 GB) vs. Teacher score, near-100% valid-JSON rate, **<300 ms laptop CPU latency**, and live **airplane-mode** radio playback.
2. **Hit 5 Partner Technologies cleanly (min. 4 required):**
   - **Distil Labs** (core offline Autonomous Radio DJ SLM)
   - **Google DeepMind / Gemini** (live online teacher/hybrid DJ comparison + built with Google Antigravity)
   - **Tavily** (real-time genre theory & production signature extraction)
   - **F13** (NULLFUNK NF-01 hardware renders, faceplate/console UI mockups & station visuals)
   - **Aikido** (full repo SAST, dependency & secret audit + documented fixes before Sunday 13:00)
3. **De-risk Early:**
   - Lock the dual schema contract in `src/schema.rs` (`DjDirective` primary + `MusicPattern` legacy) so Rust DSP, UI, and Distil Labs datasets never drift.
   - Run the first local GGUF merge/quantize/serve test on **Saturday evening** (per Distil Labs hackathon guide), NOT Sunday morning.

---

## Parallel Workstream Split (2 Teammates)

| Workstream | Owner | Focus |
|---|---|---|
| **Stream A: Rust Procedural Engine, Radio DSP & Live UI** | Member 1 | `src/schema.rs` (`DjDirective` + `MusicPattern`), endless procedural sequencer (14 genres, smooth transitions, mutation rate, role muting), Post-Apocalyptic Radio DSP (FM static, crackle, tape wear, multi-mode filter, dub delay, reverb), FM dial UI & MCP server, Gemini/Tavily/F13 clients. |
| **Stream B: Distil Labs DJ SLM, Benchmarks & Security** | Member 2 | `distil-cli` setup & credits, `distil/dj_train.jsonl` (15 seeds), test set generation & review, teacher prompt rounds, synthetic data generation (1,500 rows), `Qwen3.5-0.8B` + `Qwen3.5-2B` parallel training, GGUF export, local `<300 ms` benchmarks, Aikido audit. |

---

## Hour-by-Hour Schedule

### Saturday, Nov 28

#### 13:00 – 14:30 | Setup, Pivot & Dual Schema Lock
- [x] **Both:** Lock `DjDirective` (17-field radio DJ contract) alongside preserved `MusicPattern` contract in `src/schema.rs`.
- [x] **Stream B:** Author `distil/dj_train.jsonl` (15 validated seeds across 14 genres + `AUTO-DJ SHIFT`), `distil/job_description.json`, `distil/config.yaml`, `distil/use-case.md`, and `ARCHITECTURE.md`.
- [ ] **Stream B:** Install `distil-cli`, run `distil auth`, claim hackathon credits in Distil Labs Slack (`#general`), and verify local `llama-server` & `llama-quantize`.
- [ ] **Stream A:** Wire procedural Rust audio engine, Radio DSP (static/crackle/tape wear), and FM dial station map (`87.5 – 108.0 MHz`).

#### 14:30 – 16:00 | Distil Labs Workshop (15:00) + Teacher Rounds
- [ ] **Attend Distil Labs Workshop (15:00 · 1st Floor - Workshop Room)** — confirm best practices for compact structured JSON distillation (`Qwen3.5-0.8B` vs `Qwen3.5-2B`).
- [ ] **Stream B:** Upload `distil/` dataset (`dj_train.jsonl`), generate 100–120 test rows, review 20 rows together, run **Teacher Round 1** (2x parallel runs).
- [ ] **Stream A:** Wire `src/llm/mod.rs` to local `llama-server` (`http://127.0.0.1:8080/v1/chat/completions`) and Gemini API (`--backend gemini`) for `DjDirective` steering.
- [ ] **Stream A:** Generate F13 hardware renders & faceplate/console UI assets (`assets/concept-render-*.png`, `assets/ui-*.svg`).

#### 16:00 – 18:30 | Synthetic Dataset & Parallel Training (Iter 1)
- [ ] **Stream B:** Refine `task_description` from Teacher Round 1 errors, then **freeze prompt + judge + test set**.
- [ ] **Stream B:** Smoke 128 synthetic rows → verify 100% `DjDirective` schema bounds & genre diversity → launch 1,500-row generation.
- [ ] **Stream B:** Launch **parallel trainings** (`Qwen3.5-0.8B` and `Qwen3.5-2B`) before dinner.
- [ ] **Stream A:** Polish smooth bar-quantized transitions (`transition_bars`), `AUTO-DJ SHIFT` timer, and interactive FM dial faceplate UI.

#### 18:30 – 21:00 | Pizza (19:00) + Saturday Evening Local GGUF Smoke Test
- [ ] **Stream B:** Download Iter-1 student adapter, merge LoRA + convert to GGUF (`Q4_K_M`), serve with `llama-server` on port `8080`.
- [ ] **Both:** **End-to-end offline integration test!** Turn Wi-Fi OFF → prompt NULLFUNK NF-01 ("It's raining ash outside, warm dusty lo-fi with heavy tape wear") → verify <300 ms directive + live endless audio!
- [ ] **Stream B:** Run Distil Labs error analysis on Iter 1 → launch targeted 500-row top-up + Iter 2 training overnight.

---

### Sunday, Nov 29

#### 09:00 – 11:00 | Final Model Export & Live Demo Polish
- [ ] **Stream B:** Evaluate Iter 2 (`Qwen3.5-0.8B` vs `Qwen3.5-2B`). Pick the best student, merge → quantize to `Q4_K_M`, record real latency & accuracy numbers in `README.md`.
- [ ] **Stream A:** Polish live radio faceplate UX (FM dial sweep with inter-station static, live `dj_log` ticker, spectrum/filter readout, `AUTO-DJ SHIFT` toggle, Offline/Gemini switch).

#### 11:00 – 12:30 | Aikido Security Audit & Hardening
- [ ] **Stream B:** Run **Aikido** scan on the public GitHub repo (SAST, Cargo dependencies, secrets, config).
- [ ] **Both:** Fix all flagged vulnerabilities/warnings, re-scan until clean, and document before/after results in `SECURITY.md` and `README.md`.

#### 12:30 – 13:30 | 2-Minute Demo Video & Final Docs
- [ ] Record crisp **2-minute demo video**:
  1. Concept & WALL-E × Teenage Engineering story (15s)
  2. Live **Airplane Mode** demo — turn FM dial across wasteland stations, type mood/breakdown prompts, watch Distil SLM (`<300 ms`) steer the endless Rust synth + Radio DSP (50s)
  3. Student (`Qwen3.5-0.8B` / `2B`) vs. Teacher benchmarks + why `DjDirective` beats raw MIDI LLM generation (20s)
  4. Partner showcase: Gemini hybrid mode, Tavily style research, F13 visuals, Aikido clean scan (25s)
  5. Wrap-up (10s)
- [ ] Verify clean `git push` to public GitHub repo, all `README.md` image/doc links resolve, `.env` is NOT committed.

#### 13:30 – 14:00 | Buffer & Submission
- [ ] Submit **NULLFUNK NF-01** on Big Berlin Hack portal **before 14:00 CET** (opt into Distil Labs track + side challenges: Google DeepMind, Tavily, Aikido).
- [ ] Keep `llama-server` already running and warmed up before **15:30 Live Demos**!
