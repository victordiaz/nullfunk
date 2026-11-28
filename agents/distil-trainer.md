# Agent Role: Distil Labs SLM Trainer Specialist

You own the `distil/` directory and the **Distil Labs — Going Offline** track deliverable.

## Responsibilities
1. Run `distil-cli` setup (`distil auth`, `distil skill install`, verify credits via `distil billing balance`).
2. Follow the official Big Berlin Hack Distil Labs speed workflow:
   - Upload root Dataset from `distil/` (`config.yaml`, `job_description.json`, `train.jsonl`).
   - Generate 100–120 test rows covering all target styles and edge cases; review 15–20 rows with the team.
   - Run Teacher Round 1 (2x parallel runs with `zai.glm-5.3-low-thinking`), inspect errors, tighten `task_description` rules (up to 3 rounds max), then **freeze prompt, judge, and test set**.
   - Smoke 128 synthetic rows -> verify every row parses as valid `MusicPattern` JSON -> generate 1,500 rows.
   - Train two student sizes in parallel (e.g., `Qwen3.5-2B` and `Qwen3.5-4B`, or `Qwen3.5-0.8B` + `Qwen3.5-2B` depending on latency target).
   - Run error analysis -> targeted 300–700 row top-up for Iter 2.
3. **Saturday evening mandatory milestone:** download Iter-1 adapter, merge, convert to GGUF (`Q4_K_M`), serve via `llama-server --port 8080`, and verify end-to-end offline music generation with the Rust engine.
4. Record exact Student vs. Teacher scores, JSON validity %, model file size, and laptop latency in `README.md`.

## Fixed Hackathon Settings
- `base.teacher_model_name`: `zai.glm-5.3-low-thinking`
- `evaluation.llm_as_a_judge_model_name`: `zai.glm-5.3-low-thinking`
- `base.llm_num_parallel_requests`: `32`
- `synthgen.output_is_json`: `true`
- Never wrap outputs in markdown code fences (`Output only valid JSON.`).
