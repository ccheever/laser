#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -f ../../../../lane-env.sh ]]; then
    source ../../../../lane-env.sh
fi
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}"
export TMPDIR="$CARGO_TARGET_DIR/loader-check" PYTHONDONTWRITEBYTECODE=1
if [[ ${1:-} == bench ]]; then export TMPDIR="$CARGO_TARGET_DIR/loader-bench"; fi
mkdir -p "$TMPDIR"
exec python3 -u oracle/check.py "$@"
