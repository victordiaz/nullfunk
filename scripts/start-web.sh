#!/usr/bin/env bash
# NULLFUNK NF-01: full web studio experience (film, holograms, live Rust synth, AI steering).
# Starts the local DJ model (llama-server), makes sure the WASM synth and npm deps
# exist, then runs the Vite dev server. Ctrl+C stops everything.
#
# Usage: scripts/start-web.sh [--rebuild-wasm] [--preview] [extra vite args...]
#   --rebuild-wasm  rebuild packages/wasm-pkg from the Rust core first
#   --preview       production build + `vite preview` instead of the dev server
# Env:   NULLFUNK_MODEL, NULLFUNK_SLM_THREADS, LLAMA_SERVER_BIN, NULLFUNK_NO_LLM=1
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# The Vite proxy (/api/llm) is hardwired to 127.0.0.1:8080.
export NULLFUNK_SLM_PORT=8080
# shellcheck source=lib/llama.sh
source "$REPO_ROOT/scripts/lib/llama.sh"

WEB_DIR="$REPO_ROOT/apps/web"
WASM_PKG="$REPO_ROOT/packages/wasm-pkg"
REBUILD_WASM=0
PREVIEW=0
VITE_ARGS=()
for arg in "$@"; do
  case "$arg" in
    --rebuild-wasm) REBUILD_WASM=1 ;;
    --preview) PREVIEW=1 ;;
    *) VITE_ARGS+=("$arg") ;;
  esac
done

trap nf_stop_llama EXIT
trap 'exit 130' INT TERM

# 1. WebAssembly synth core
if [[ "$REBUILD_WASM" == "1" || ! -f "$WASM_PKG/nullfunk_wasm_bg.wasm" ]]; then
  command -v wasm-bindgen >/dev/null || {
    nf_log "wasm-bindgen not found: cargo install wasm-bindgen-cli"
    exit 1
  }
  nf_log "Building WebAssembly synth core..."
  (cd "$REPO_ROOT" &&
    cargo build --release --target wasm32-unknown-unknown -p nullfunk-wasm &&
    wasm-bindgen --target web --out-dir "$WASM_PKG" \
      target/wasm32-unknown-unknown/release/nullfunk_wasm.wasm)
fi

# 2. npm dependencies (install when missing or when the lockfile changed)
if [[ ! -d "$WEB_DIR/node_modules" || "$WEB_DIR/package-lock.json" -nt "$WEB_DIR/node_modules/.package-lock.json" ]]; then
  nf_log "Installing web dependencies..."
  (cd "$WEB_DIR" && npm install)
fi

# 3. In-browser model (optional tier)
if [[ ! -d "$REPO_ROOT/distil/models/onnx-qwen3-0.6b-v3" ]]; then
  nf_log "No WebGPU ONNX model; get it with ./distil/download_models.sh onnx (optional)."
fi

# 4. Local model server (preferred AI tier)
nf_start_llama

# 5. Web studio
cd "$WEB_DIR"
if [[ "$PREVIEW" == "1" ]]; then
  nf_log "Building production bundle..."
  npm run build
  nf_log "Serving production build. Ctrl+C stops everything."
  npx vite preview --open "${VITE_ARGS[@]}"
else
  nf_log "Starting web studio. Ctrl+C stops everything."
  npx vite --open "${VITE_ARGS[@]}"
fi
