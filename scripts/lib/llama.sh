# shellcheck shell=bash
# Shared helpers for the NULLFUNK launchers: find, start and stop a local llama-server.
# Source this file; it expects REPO_ROOT to be set.

NF_PORT="${NULLFUNK_SLM_PORT:-8080}"
NF_THREADS="${NULLFUNK_SLM_THREADS:-4}"
NF_MODEL="${NULLFUNK_MODEL:-$REPO_ROOT/distil/nullfunk-dj-v3-qwen3-0.6b-q4.gguf}"
NF_LLAMA_LOG="${NULLFUNK_LLAMA_LOG:-${TMPDIR:-/tmp}/nullfunk-llama-server.log}"
NF_LLAMA_PID=""

nf_log() { printf '\033[1;33m[nullfunk]\033[0m %s\n' "$*"; }

nf_find_llama_server() {
  local candidate
  for candidate in \
    "${LLAMA_SERVER_BIN:-}" \
    "$HOME/.local/opt/llama-cpp-vulkan/llama-server" \
    "$HOME/.local/opt/llama-cpp/llama-server" \
    "$HOME/.local/bin/llama-server" \
    "/usr/local/bin/llama-server"; do
    if [[ -n "$candidate" && -x "$candidate" ]]; then
      echo "$candidate"
      return 0
    fi
  done
  command -v llama-server 2>/dev/null
}

nf_llama_healthy() {
  curl -fsS "http://127.0.0.1:${NF_PORT}/health" >/dev/null 2>&1
}

# Start llama-server in the background unless one is already listening.
# Never fatal: on any problem the apps fall back to the built-in Rust director.
nf_start_llama() {
  if [[ "${NULLFUNK_NO_LLM:-0}" == "1" ]]; then
    nf_log "NULLFUNK_NO_LLM=1: skipping llama-server (built-in fallback director)."
    return 0
  fi
  if nf_llama_healthy; then
    nf_log "Reusing llama-server already running on 127.0.0.1:${NF_PORT}"
    return 0
  fi
  if [[ ! -f "$NF_MODEL" ]]; then
    nf_log "Model not found: $NF_MODEL"
    nf_log "Run ./distil/download_models.sh gguf to get it. Continuing with the fallback director."
    return 0
  fi

  local bin
  if ! bin="$(nf_find_llama_server)"; then
    nf_log "llama-server not found (set LLAMA_SERVER_BIN). Continuing with the fallback director."
    return 0
  fi

  local gpu_args=()
  if [[ "$bin" == *vulkan* ]]; then
    local dev
    dev="$("$bin" --list-devices 2>/dev/null | awk '/Vulkan[0-9]+:.*(NVIDIA|Radeon|AMD)/ {sub(/:.*/, "", $1); print $1; exit}')"
    if [[ -n "$dev" ]]; then
      gpu_args=(--device "$dev" -ngl 99)
      nf_log "Starting llama-server on GPU ($dev): $(basename "$NF_MODEL")"
    else
      gpu_args=(-ngl 99)
      nf_log "Starting llama-server (Vulkan): $(basename "$NF_MODEL")"
    fi
  else
    nf_log "Starting llama-server on CPU: $(basename "$NF_MODEL")"
  fi

  "$bin" -m "$NF_MODEL" --jinja --reasoning off \
    --host 127.0.0.1 --port "$NF_PORT" -t "$NF_THREADS" -c 2048 \
    "${gpu_args[@]}" >"$NF_LLAMA_LOG" 2>&1 &
  NF_LLAMA_PID=$!

  printf '\033[1;33m[nullfunk]\033[0m Waiting for model on 127.0.0.1:%s' "$NF_PORT"
  local _
  for _ in $(seq 1 120); do
    if nf_llama_healthy; then
      echo " ready"
      return 0
    fi
    if ! kill -0 "$NF_LLAMA_PID" 2>/dev/null; then
      echo " failed"
      nf_log "llama-server exited; see $NF_LLAMA_LOG. Continuing with the fallback director."
      NF_LLAMA_PID=""
      return 0
    fi
    printf '.'
    sleep 0.25
  done
  echo " still loading (continuing; it will be used once ready)"
}

nf_stop_llama() {
  if [[ -n "$NF_LLAMA_PID" ]] && kill -0 "$NF_LLAMA_PID" 2>/dev/null; then
    nf_log "Stopping llama-server (PID $NF_LLAMA_PID)"
    kill "$NF_LLAMA_PID" 2>/dev/null || true
    wait "$NF_LLAMA_PID" 2>/dev/null || true
  fi
  NF_LLAMA_PID=""
}
