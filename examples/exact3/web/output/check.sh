#!/usr/bin/env bash
# Runs from any checkout. Tools and trees come from the environment:
# LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN, RUST_TREE (Exact3 at EXACT3_PIN),
# CARGO_TARGET_DIR and LASER_CACHE_DIR. Usage: ./check.sh [check|replay|record|bench]
set -euo pipefail
: "${LASER:?set LASER to the pinned laser binary}"
: "${K_PIN:?set K_PIN (source the k-port env.sh)}"
: "${EXACT3_PIN:?set EXACT3_PIN}"
: "${RUST_TREE:?set RUST_TREE to the Exact3 tree at EXACT3_PIN}"
: "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR}"
: "${LASER_CACHE_DIR:?set LASER_CACHE_DIR}"
export CARGO_NET_OFFLINE=true
export CARGO_PROFILE_TEST_DEBUG=0
export CARGO_PROFILE_RELEASE_LTO=false
cd "$(dirname "${BASH_SOURCE[0]}")"
export TMPDIR="$CARGO_TARGET_DIR/web-output"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
python3 -B oracle/check.py "${1:-check}"
