#!/usr/bin/env bash
set -euo pipefail

# NULLFUNK NF-01 v3 — One-Command Offline Model Downloader (from Hugging Face Hub)
#
# Downloads the Distil Labs fine-tuned compact v3 Qwen3-0.6B weights from:
#   https://huggingface.co/imanolgo/nullfunk-dj-v3-qwen3-0.6b
#
# Usage:
#   ./distil/download_models.sh          # downloads BOTH WebGPU ONNX (538 MB) + GGUF Q4_K_M (378 MB)
#   ./distil/download_models.sh onnx     # downloads ONLY WebGPU ONNX q4f16 for apps/web
#   ./distil/download_models.sh gguf     # downloads ONLY GGUF Q4_K_M for Android / wllama / llama-server

MODE="${1:-all}"
HF_REPO="${NULLFUNK_HF_REPO:-imanolgo/nullfunk-dj-v3-qwen3-0.6b}"
BASE_URL="https://huggingface.co/${HF_REPO}/resolve/main"
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ONNX_DIR="$REPO_ROOT/distil/models/onnx-qwen3-0.6b-v3"
GGUF_OUT="$REPO_ROOT/distil/nullfunk-dj-v3-qwen3-0.6b-q4.gguf"

fetch() {
  local url="$1"
  local dest="$2"
  mkdir -p "$(dirname "$dest")"
  echo "  -> Downloading $(basename "$dest")..."
  curl -fL --retry 3 --progress-bar "$url" -o "$dest"
}

if [[ "$MODE" == "all" || "$MODE" == "onnx" ]]; then
  echo "=== Downloading WebGPU ONNX Q4F16 -> $ONNX_DIR ==="
  for f in config.json generation_config.json tokenizer.json tokenizer_config.json chat_template.jinja special_tokens_map.json vocab.json merges.txt; do
    fetch "${BASE_URL}/${f}" "${ONNX_DIR}/${f}"
  done
  fetch "${BASE_URL}/onnx/model_q4f16.onnx" "${ONNX_DIR}/onnx/model_q4f16.onnx"
  fetch "${BASE_URL}/onnx/model_q4f16.onnx.data" "${ONNX_DIR}/onnx/model_q4f16.onnx.data"
  echo "WebGPU ONNX ready at: $ONNX_DIR"
fi

if [[ "$MODE" == "all" || "$MODE" == "gguf" ]]; then
  echo "=== Downloading GGUF Q4_K_M -> $GGUF_OUT ==="
  fetch "${BASE_URL}/gguf/nullfunk-dj-v3-qwen3-0.6b-q4.gguf" "$GGUF_OUT"
  echo "GGUF Q4_K_M ready at: $GGUF_OUT"
fi

echo ""
echo "Done! Everything is cached locally for 100% offline use:"
echo "  - 3D Web App (WebGPU + WASM fallback): cd apps/web && npm run dev"
echo "  - Local llama-server: llama-server -m distil/nullfunk-dj-v3-qwen3-0.6b-q4.gguf --jinja --reasoning off --port 8080 -t 4 -c 2048"
echo "  - Android push: adb push distil/nullfunk-dj-v3-qwen3-0.6b-q4.gguf /sdcard/Android/data/ai.technooligarchs.nullfunk/files/"
