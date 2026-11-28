# Weekend Execution Plan — BIG BERLIN HACK

**Team:** `techno-oligarchs` (2 members)  
**Hard Deadline:** **Sunday, Nov 29, 2026 — 14:00 CET** (Competition Opt-In & Project Submission)  
**Live Demos:** Sunday 15:30 CET · **Awards:** 16:30 CET

---

## Winning Strategy

1. **Nail the Main Track (*Distil Labs — Going Offline*, €2,500 + Finalist slot for €10,000):**
   - Bounded, high-signal task: natural-language musical prompt -> strict multi-track MIDI JSON (`MusicPattern`).
   - Show hard numbers: Student vs. Teacher score, valid-JSON rate, model size (~1.2–2.5 GB), and live **airplane-mode** playback on the laptop.
2. **Hit 5 Partner Technologies cleanly (min. 4 required):**
   - **Distil Labs** (core offline SLM)
   - **Google DeepMind / Gemini** (live online comparison/arrangement mode + built with Google Antigravity)
   - **Tavily** (real-time music theory & genre research -> structured style briefs & training seeds)
   - **F13** (precision cover art generation for generated tracks)
   - **Aikido** (full repo security audit + documented fixes before Sunday 13:00)
3. **De-risk Early:**
   - Freeze the `MusicPattern` JSON schema (`src/schema.rs`) in Hour 1 so the Rust engine and Distil Labs dataset never drift.
   - Run the first local GGUF merge/quantize/serve test on **Saturday evening** (per Distil Labs hackathon guide), NOT Sunday morning.

---

## Parallel Workstream Split (2 Teammates)

| Workstream | Owner | Focus |
|---|---|---|
| **Stream A: Rust Music Engine & Live UX** | Member 1 | `src/schema.rs`, real-time polyphonic synth & audio output (`cpal`/WAV), `.mid` export, `llama-server` & Gemini clients, live CLI/TUI or minimal web player, F13 cover art display. |
| **Stream B: Distil Labs SLM & Data/Security** | Member 2 | `distil-cli` setup & credits, Tavily style research, test set generation & review, teacher prompt rounds (1–3), synthetic data generation, 2B + 4B parallel training, GGUF export, local benchmarks, Aikido audit. |

---

## Hour-by-Hour Schedule

### Saturday, Nov 28

#### 13:00 – 14:30 | Lunch, Setup & Schema Lock
- [ ] **Both:** Freeze `src/schema.rs` (`MusicPattern` JSON schema) — no breaking changes after 14:30.
- [ ] **Stream B:** Install `distil-cli`, run `distil auth`, `distil skill install`, claim hackathon credits in Distil Labs Slack (`#general`).
- [ ] **Stream B:** Install `llama.cpp` locally (`llama-server`, `llama-quantize`) so Sunday morning has zero install friction.
- [ ] **Stream A:** Verify `cargo build` and `cargo run -- demo` produce playable `.mid` and `.wav` files; add real-time audio playback (`cpal` / `rodio` or system audio player).

#### 14:30 – 16:00 | Distil Labs Workshop (15:00) + Teacher Rounds
- [ ] **Attend Distil Labs Workshop (15:00 · 1st Floor - Workshop Room)** — ask Vineeth/Maciej/Lev any edge questions on JSON MIDI outputs.
- [ ] **Stream B:** Upload root dataset (`distil/`), generate 100–120 test rows, review 20 rows together, run **Teacher Round 1** (2x parallel runs).
- [ ] **Stream A:** Wire `src/llm/mod.rs` to local `llama-server` (OpenAI-compatible `/v1/chat/completions`) and Gemini API (`--backend gemini`).
- [ ] **Stream A:** Wire `src/integrations/tavily.rs` to fetch genre theory (BPM, scale, drum pattern, chord progression) and inject it into prompts.

#### 16:00 – 18:30 | First Synthetic Dataset & Parallel Training (Iter 1)
- [ ] **Stream B:** Refine `task_description` from Teacher Round 1 errors (Round 2 if needed), then **freeze prompt + judge + test set**.
- [ ] **Stream B:** Smoke 128 synthetic rows -> verify valid MIDI JSON & genre diversity -> launch 1,500-row generation.
- [ ] **Stream B:** Launch **parallel trainings** (`Qwen3.5-2B` and `Qwen3.5-4B` or `Qwen3.5-0.8B` + `Qwen3.5-2B`) before dinner.
- [ ] **Stream A:** Build real-time audio synthesis improvements (kick/snare/hi-hat drum synth, saw/square bass with low-pass filter, lush chord pads, arpeggiator/lead) so generated MIDI actually sounds awesome live!
- [ ] **Stream A:** Wire `src/integrations/f13.rs` to generate matching precision cover art for each track.

#### 18:30 – 21:00 | Pizza (19:00) + Saturday Evening Local GGUF Smoke Test
- [ ] **Stream B:** Download Iter-1 student adapter, build Python merge venv, merge + convert to GGUF (`Q4_K_M`), serve with `llama-server` on port `8080`.
- [ ] **Both:** **End-to-end offline integration test!** Turn Wi-Fi OFF -> run `cargo run -- generate --backend offline` -> hear real music play from the Rust synth!
- [ ] **Stream B:** Run Distil Labs error analysis on Iter 1 -> identify top failure mode (e.g., off-scale notes, short bars, or malformed JSON) -> launch targeted 500-row top-up + Iter 2 training overnight.

---

### Sunday, Nov 29

#### 09:00 – 11:00 | Final Model Export & Polish
- [ ] **Stream B:** Evaluate Iter 2 (and Iter 3 if needed). Pick the best student model, merge -> quantize to GGUF (`Q4_K_M`), verify local score & latency.
- [ ] **Stream B:** Update benchmark table in `README.md` with real Student vs. Teacher scores, JSON validity %, and laptop latency.
- [ ] **Stream A:** Polish live demo UX (clean CLI/TUI or minimal local web UI displaying live step sequencer, MIDI piano roll, F13 cover art, Tavily style card, and Offline/Gemini toggle).

#### 11:00 – 12:30 | Aikido Security Audit & Hardening
- [ ] **Stream B:** Run **Aikido** scan on the public GitHub repo (SAST, Cargo dependencies, secrets, IaC/config).
- [ ] **Both:** Fix all flagged vulnerabilities/warnings, re-scan until clean, and document before/after results in `SECURITY.md` and `README.md`.

#### 12:30 – 13:30 | 2-Minute Demo Video & Final Docs
- [ ] Record crisp **2-minute Loom/screen demo**:
  1. Problem & architecture (15s)
  2. Live offline generation in **Airplane Mode** — prompt -> Distil SLM -> Rust synth plays audio + exports `.mid` (45s)
  3. Student vs. Teacher benchmark + model size comparison (20s)
  4. Partner integrations: Tavily style research, Gemini comparison mode, F13 cover art, Aikido clean security badge (30s)
  5. Wrap-up (10s)
- [ ] Verify clean `git push` to public GitHub repo, `README.md` links work, `.env` is NOT committed.

#### 13:30 – 14:00 | Buffer & Submission
- [ ] Submit project on Big Berlin Hack portal **before 14:00 CET** (opt into Distil Labs track + side challenges: Google DeepMind, Tavily, Aikido).
- [ ] Keep `llama-server` already running and warmed up before **15:30 Live Demos**!
