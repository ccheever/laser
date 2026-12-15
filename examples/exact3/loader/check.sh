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
if [[ ${1:-} == mutate || ${1:-} == bounds ]]; then
    exec python3 -u oracle/audit.py "$1"
fi
if [[ $# == 0 || ${1:-} == all ]]; then
    python3 -u oracle/check.py
    python3 -u oracle/audit.py bounds
    if [[ ${1:-} == all ]]; then
        python3 -u oracle/audit.py mutate
    fi
else
    exec python3 -u oracle/check.py "$@"
fi
