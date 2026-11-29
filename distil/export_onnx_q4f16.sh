#!/usr/bin/env bash
set -euo pipefail

# NULLFUNK NF-01 v3 — End-to-End Export Pipeline for Fine-Tuned Qwen3-0.6B
#
# Converts a merged HuggingFace Qwen3-0.6B checkpoint (from Distil Labs) into:
#   1) Self-hosted ONNX q4f16 for 100% offline Browser WebGPU (@huggingface/transformers)
#      -> distil/models/onnx-qwen3-0.6b-v3/ (and optional symlink/copy to onnx-qwen3-0.6b-v2/)
#   2) GGUF Q4_K_M + Q8_0 for Android ARM64 (libllama_android.so), Browser WASM (wllama),
#      and local desktop llama-server
#      -> distil/nullfunk-dj-v3-qwen3-0.6b-q4.gguf
#
# Usage:
#   ./distil/export_onnx_q4f16.sh /path/to/merged-qwen3-0.6b-hf [out_tag]
#
# Prerequisites (training/export machine):
#   pip install -U "optimum[onnxruntime]" onnxruntime-genai transformers huggingface_hub onnx
#   (Optional for GGUF): llama.cpp checkout in LLAMA_CPP_DIR with convert_hf_to_gguf.py & llama-quantize

MERGED_HF_DIR="${1:?Usage: $0 <merged_hf_model_dir> [tag=v3]}"
TAG="${2:-v3}"
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ONNX_OUT_DIR="$REPO_ROOT/distil/models/onnx-qwen3-0.6b-${TAG}"
ONNX_FP32_TMP="/tmp/nullfunk-qwen3-0.6b-${TAG}-onnx-fp32"
GGUF_FP16_TMP="/tmp/nullfunk-qwen3-0.6b-${TAG}-f16.gguf"
GGUF_Q4_OUT="$REPO_ROOT/distil/nullfunk-dj-${TAG}-qwen3-0.6b-q4.gguf"

echo "=== [1/3] Exporting merged Qwen3-0.6B HF checkpoint -> ONNX (with KV cache) ==="
rm -rf "$ONNX_FP32_TMP" "$ONNX_OUT_DIR"
mkdir -p "$ONNX_OUT_DIR/onnx"

optimum-cli export onnx \
  --model "$MERGED_HF_DIR" \
  --task text-generation-with-past \
  --dtype fp16 \
  "$ONNX_FP32_TMP"

echo "=== [2/3] Quantizing ONNX -> q4f16 for @huggingface/transformers WebGPU ==="
# Copy tokenizer & config assets required by @huggingface/transformers
for f in config.json generation_config.json tokenizer.json tokenizer_config.json vocab.json merges.txt special_tokens_map.json chat_template.jinja; do
  if [[ -f "$ONNX_FP32_TMP/$f" ]]; then
    cp "$ONNX_FP32_TMP/$f" "$ONNX_OUT_DIR/$f"
  elif [[ -f "$MERGED_HF_DIR/$f" ]]; then
    cp "$MERGED_HF_DIR/$f" "$ONNX_OUT_DIR/$f"
  fi
done

# Quantize MatMul weights to 4-bit block-wise (block_size=32) with fp16 activations -> model_q4f16.onnx
python3 - "$ONNX_FP32_TMP/model.onnx" "$ONNX_OUT_DIR/onnx/model_q4f16.onnx" << 'PYEOF'
import sys
from pathlib import Path
import onnx
from onnxruntime.quantization import matmul_nbits_quantizer

src, dst = sys.argv[1], sys.argv[2]
print(f"Quantizing {src} -> {dst} (Q4F16, block_size=32, symmetric=True)...")
quant = matmul_nbits_quantizer.MatMulNBitsQuantizer(
    model=src,
    block_size=32,
    is_symmetric=True,
    accuracy_level=4,
)
quant.process()
quant.model.save_model_to_file(dst, use_external_data_format=True)
print("Saved Q4F16 ONNX model:", Path(dst).stat().st_size / (1024 * 1024), "MB (graph)")
for ext in Path(dst).parent.glob("*.onnx_data"):
    print("  External weights:", ext.name, f"{ext.stat().st_size / (1024 * 1024):.1f} MB")
PYEOF

echo "ONNX Q4F16 bundle ready at: $ONNX_OUT_DIR"
ls -lh "$ONNX_OUT_DIR" "$ONNX_OUT_DIR/onnx"

echo "=== [3/3] Optional GGUF Q4_K_M export for Android ARM64 & Browser wllama ==="
if [[ -n "${LLAMA_CPP_DIR:-}" && -f "$LLAMA_CPP_DIR/convert_hf_to_gguf.py" ]]; then
  python3 "$LLAMA_CPP_DIR/convert_hf_to_gguf.py" "$MERGED_HF_DIR" \
    --outfile "$GGUF_FP16_TMP" --outtype f16
  QUANT_BIN="$(command -v llama-quantize || echo "$LLAMA_CPP_DIR/build/bin/llama-quantize")"
  "$QUANT_BIN" "$GGUF_FP16_TMP" "$GGUF_Q4_OUT" Q4_K_M
  rm -f "$GGUF_FP16_TMP"
  echo "GGUF Q4_K_M ready at: $GGUF_Q4_OUT"
  ls -lh "$GGUF_Q4_OUT"
else
  echo "Skipping GGUF export (set LLAMA_CPP_DIR=/path/to/llama.cpp to also emit Q4_K_M GGUF)."
fi

echo "=== Done! To serve in apps/web offline WebGPU, ensure apps/web/vite.config.ts points to $ONNX_OUT_DIR ==="
