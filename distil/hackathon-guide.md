# Distil Labs Hackathon Training & Laptop Inference Guide (NULLFUNK NF-01)

Adapted from the official Distil Labs Hackathon reference for **NULLFUNK NF-01** (`Qwen3.5-0.8B` & `Qwen3.5-2B` Autonomous Radio DJ).

---

## 1. CLI Setup

```bash
distil --version || curl -fsSL https://cli-assets.distillabs.ai/install.sh | sh
distil update
distil auth
distil skill install
distil billing balance
```

---

## 2. Dataset Strategy (Gemini Teacher → Pre-Validated `train.jsonl` + `test.jsonl`)

Instead of spending platform credits/queue time on Distil `synthgen` (`make-rows`), NULLFUNK NF-01 generates its own schema-verified dataset using **Gemini** via `distil/generate_teacher_samples.py`:

1. **Generate 1,650 validated rows** (prepends the 22 gold seeds from `distil/dj_train.jsonl`, enforces all 17 `DjDirective` bounds, canonical 14-station FM band map, and zero DSP jargon in `dj_log`):
   ```bash
   python3 distil/generate_teacher_samples.py \
     --provider gemini \
     --gemini-model gemini-2.5-flash \
     --count 1650 \
     --workers 10 \
     --resume \
     --out distil/teacher_samples_gemini.jsonl

   python3 distil/generate_teacher_samples.py --validate-only distil/teacher_samples_gemini.jsonl
   ```
2. **Create a clean, strictly disjoint split** in `distil/dataset/`:
   - `distil/dataset/train.jsonl` (~1,500 rows)
   - `distil/dataset/test.jsonl` (150 rows — **zero input overlap** with `train.jsonl`)
   - `distil/dataset/job_description.json` (copy verbatim from `distil/job_description.json`)
3. **Spot-check 15–20 rows of `test.jsonl`** before freezing to ensure prompts and `dj_log` tone match the real radio experience.
4. **Freeze `task_description` and `llm_as_a_judge_instructions` in `job_description.json`** once teacher evaluation passes — changing the system prompt after freezing voids prior scores.

---

## 3. Fast Hackathon Config (`distil/config.yaml`)

Platform defaults are tuned for large production runs. Use these hackathon-fast settings:

```yaml
base:
  task: question-answering
  student_model_name: Qwen3.5-0.8B          # Also train Qwen3.5-2B in parallel!
  teacher_model_name: zai.glm-5.3-low-thinking
  llm_num_parallel_requests: 32             # Biggest speed lever (8x wider than default 4)
tuning:
  num_train_epochs: 2                       # 2–3 epochs for structured JSON
  per_device_train_batch_size: 4            # 4 x 4 = effective batch 16 (avoids GPU OOM on JSON)
  gradient_accumulation_steps: 4
  learning_rate: 2e-4
evaluation:
  llm_as_a_judge_model_name: zai.glm-5.3-low-thinking  # Keep judge identical across all runs
```

### Iteration Rules
- **Run in parallel, never in a queue:** Submit teacher evaluation runs together, and **train `Qwen3.5-0.8B` and `Qwen3.5-2B` in parallel** on the exact same dataset (~30 min for 2B, eval included).
- **Target = teacher score:** A student can match or beat the teacher (especially when bad training rows are filtered out beforehand).
- **If the student fails where the teacher succeeds:** Add 300–700 targeted rows aimed at that failure mode (never replace existing good rows; training data only grows, up to ~3,000 rows max).
- **Skip for speed:** Skip memory-smoke before training (batch `4 x 4` fits cleanly); if GPU OOM ever occurs, halve `per_device_train_batch_size`, double `gradient_accumulation_steps`, or set `tuning.memory_optimized_training: 1`. (Jobs cancelled/failed within 30 min are refunded.)

---

## 4. Download, Merge, Quantize & Serve Locally (`llama-server`)

Ensure ~15 GB free disk space (for base model + merged copy + f16 + quantized GGUF; delete merged & f16 files afterward).

```bash
# 1. Download trained SLM adapter from Distil Labs
distil slm download --destination distil/models/my-model <slm-id>
tar -xf distil/models/my-model/model.tar -C distil/models/my-model

# 2. Merge LoRA adapter (IMPORTANT: Qwen3.5 is a VL architecture — use Distil's merge.py,
#    standard AutoModelForCausalLM / PEFT merge throws NoMatchingPeftModuleError!)
.venv/bin/python examples/tools/merge.py distil/models/my-model distil/models/my-model-merged

# 3. Convert to GGUF (f16)
.venv/bin/python llama.cpp-src/convert_hf_to_gguf.py distil/models/my-model-merged \
  --outfile distil/models/my-model-f16.gguf --outtype f16

# 4. Quantize:
#    - Use Q8_0 for < 1B models (Qwen3.5-0.8B -> ~774 MB, ~150 ms/response)
#    - Use Q4_K_M for 2B models (Qwen3.5-2B -> ~1.2 GB)
llama-quantize distil/models/my-model-f16.gguf distil/nullfunk-dj.gguf Q8_0

# 5. Serve locally (disable Qwen3.5 thinking tokens so output is strict raw JSON!)
llama-server -m distil/nullfunk-dj.gguf --jinja --port 8080 \
  --chat-template-kwargs '{"enable_thinking": false}'
```

---

## 5. End-to-End Smoke Test with `labs/radio-director`

With `llama-server` running on `127.0.0.1:8080`:

```bash
cd labs/radio-director
cargo run -- direct --prompt "It's 3 AM, ash rain on the roof, I can't sleep" --dry-run
cargo run -- direct --prompt "Drop the drums and let the static breathe" --dry-run
```

---

## 6. Common Gotchas

- **`NoMatchingPeftModuleError` during merge:** Qwen3.5 is a vision-language model class; use Distil's `merge.py` (which loads the correct VL class).
- **Answers wrapped in markdown fences:** Always pass `--chat-template-kwargs '{"enable_thinking": false}'` to `llama-server` and keep the verbatim system prompt from `distil/job_description.json`.
- **`ECONNRESET` on upload:** Retry the `distil` upload command.
- **Invalid task names:** Use `question-answering` (for JSON directives) or `chat-completion` (for tool-calling agents) — never `classification` or `chat-completion-agentic`.
