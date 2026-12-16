#!/usr/bin/env bash
set -euo pipefail
if [ -n "${LANE_ROOT:-}" ]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?set RUST_TREE}/rust}"
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_PANIC=unwind
export PYTHONDONTWRITEBYTECODE=1
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export TMPDIR="$CARGO_TARGET_DIR"
unset WH_BENCH
if [ "${1:-}" = bench ]; then export WH_BENCH=1; fi
python3 oracle/check.py "$@"
if [ "${1:-}" != bench ]; then
    python3 oracle/supplement.py
    python3 oracle/more.py
    python3 oracle/finish.py
fi
