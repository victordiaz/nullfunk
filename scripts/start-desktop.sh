#!/usr/bin/env bash
# NULLFUNK NF-01: full desktop experience.
# Starts the local DJ model (llama-server), builds and launches the native GUI,
# and stops the model server when the GUI closes.
#
# Usage: scripts/start-desktop.sh [FREQ_MHZ]      (default 91.3)
# Env:   NULLFUNK_MODEL, NULLFUNK_SLM_PORT, NULLFUNK_SLM_THREADS,
#        LLAMA_SERVER_BIN, NULLFUNK_NO_LLM=1 (skip the model)
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=lib/llama.sh
source "$REPO_ROOT/scripts/lib/llama.sh"

START_FREQ="${1:-91.3}"

trap nf_stop_llama EXIT
trap 'exit 130' INT TERM

cd "$REPO_ROOT"

nf_start_llama
export LLAMA_SERVER_URL="http://127.0.0.1:${NF_PORT}/v1/chat/completions"

nf_log "Building desktop app (release)..."
cargo build --release -p nullfunk-audio-engine

nf_log "Launching NF-01 at ${START_FREQ} MHz. Try: 'salty green', 'spicy berlin', 'drop the drums'"
"$REPO_ROOT/target/release/nullfunk-audio-engine" radio --freq "$START_FREQ"
