#!/usr/bin/env bash
set -euo pipefail

# NULLFUNK NF-01 — One-Command Launcher
# Starts local offline Distil Labs Qwen3.5-0.8B (llama-server on 127.0.0.1:8080)
# and launches the native NULLFUNK NF-01 Radio Hardware GUI.
# Closing the GUI cleanly stops the spawned llama-server.

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
MODEL_PATH="${NULLFUNK_MODEL:-$REPO_ROOT/distil/nullfunk-dj.gguf}"
PORT="${NULLFUNK_SLM_PORT:-8080}"
THREADS="${NULLFUNK_SLM_THREADS:-4}"
START_FREQ="${1:-91.3}"

LLAMA_PID=""
cleanup() {
  if [[ -n "$LLAMA_PID" ]] && kill -0 "$LLAMA_PID" 2>/dev/null; then
    echo ""
    echo "[nullfunk] Stopping local llama-server (PID $LLAMA_PID)..."
    kill "$LLAMA_PID" 2>/dev/null || true
    wait "$LLAMA_PID" 2>/dev/null || true
  fi
}
trap cleanup EXIT INT TERM

find_llama_server() {
  for candidate in \
    "$HOME/.local/opt/llama-cpp-vulkan/llama-server" \
    "$HOME/.local/opt/llama-cpp/llama-server" \
    "$HOME/.local/bin/llama-server" \
    "/usr/local/bin/llama-server"; do
    if [[ -x "$candidate" ]]; then
      echo "$candidate"
      return 0
    fi
  done
  if command -v llama-server >/dev/null 2>&1; then
    command -v llama-server
    return 0
  fi
  return 1
}

# 1. Start local llama-server if not already listening on $PORT
if curl -fsS "http://127.0.0.1:${PORT}/health" >/dev/null 2>&1; then
  echo "[nullfunk] Reusing existing llama-server on http://127.0.0.1:${PORT}"
elif [[ -f "$MODEL_PATH" ]]; then
  if LLAMA_BIN="$(find_llama_server)"; then
    GPU_ARGS=()
    if [[ "$LLAMA_BIN" == *vulkan* ]]; then
      # Prefer discrete NVIDIA/AMD Vulkan device if available (keeps CPU 100% free for audio)
      VK_DEV="$("$LLAMA_BIN" --list-devices 2>/dev/null | awk '/Vulkan[0-9]+:.*(NVIDIA|Radeon|AMD)/ {sub(/:.*/, "", $1); print $1; exit}')"
      if [[ -n "$VK_DEV" ]]; then
        GPU_ARGS=(--device "$VK_DEV" -ngl 99)
        echo "[nullfunk] Starting offline Distil Labs Qwen3.5-0.8B on GPU ($VK_DEV)..."
      else
        GPU_ARGS=(-ngl 99)
        echo "[nullfunk] Starting offline Distil Labs Qwen3.5-0.8B (Vulkan GPU)..."
      fi
    else
      echo "[nullfunk] Starting offline Distil Labs Qwen3.5-0.8B on CPU (${MODEL_PATH})..."
    fi
    "$LLAMA_BIN" \
      -m "$MODEL_PATH" \
      --jinja \
      --host 127.0.0.1 \
      --port "$PORT" \
      --reasoning off \
      -t "$THREADS" \
      -c 2048 \
      "${GPU_ARGS[@]}" \
      >/tmp/nullfunk-llama-server.log 2>&1 &
    LLAMA_PID=$!

    printf "[nullfunk] Waiting for local SLM on 127.0.0.1:%s" "$PORT"
    for _ in $(seq 1 40); do
      if curl -fsS "http://127.0.0.1:${PORT}/health" >/dev/null 2>&1; then
        echo " ready!"
        break
      fi
      if ! kill -0 "$LLAMA_PID" 2>/dev/null; then
        echo " failed!"
        echo "[nullfunk] Check /tmp/nullfunk-llama-server.log for details."
        LLAMA_PID=""
        break
      fi
      printf "."
      sleep 0.25
    done
  else
    echo "[nullfunk] Warning: llama-server not found; GUI will run with offline heuristic fallback."
  fi
else
  echo "[nullfunk] Warning: $MODEL_PATH not found; GUI will run with offline heuristic fallback."
fi

# 2. Build release binary if missing
ENGINE_DIR="$REPO_ROOT/labs/audio-engine"
ENGINE_BIN="$ENGINE_DIR/target/release/techno-oligarchs"
if [[ ! -x "$ENGINE_BIN" ]]; then
  echo "[nullfunk] Building optimized release audio-engine..."
  (cd "$ENGINE_DIR" && cargo build --release)
fi

# 3. Launch the native NULLFUNK NF-01 Radio Hardware GUI (cleanup trap stops llama-server on exit)
echo "[nullfunk] Launching NULLFUNK NF-01 GUI at ${START_FREQ} MHz..."
echo "[nullfunk] Try typing in the DJ box: 'salty green' | 'spicy berlin' | 'It'\''s 3 AM, ash rain on the roof, I can'\''t sleep' | 'Stay on this station, drop the drums'"
cd "$ENGINE_DIR"
"$ENGINE_BIN" radio --freq "$START_FREQ"
