#!/bin/bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
cd "$(dirname "$0")"
if [[ $# == 1 && $1 == build ]]; then
    # This entry point also runs in a clean K checkout with no Rust tree.
    export TMPDIR="${ENGINE_SCRATCH:-${CARGO_TARGET_DIR:-${TMPDIR:-/tmp}}}/exact-text-build"
    mkdir -p "$TMPDIR"
    export CLANG_MODULE_CACHE_PATH="$TMPDIR/clang"
    exec python3 -B oracle/groups.py build
fi
if [[ -n "${LANE_ROOT:-}" ]]; then
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
    export TMPDIR="$LANE_ROOT/scratch"
else
    : "${RUST_TREE:?Set RUST_TREE to the pinned Exact3 checkout}"
    export TMPDIR="${CARGO_TARGET_DIR:?}/exact-text-check"
fi
if [[ -n "${ENGINE_SCRATCH:-}" ]]; then
    export TMPDIR="$ENGINE_SCRATCH"
    export LASER_CACHE_DIR="$TMPDIR/cache" CARGO_TARGET_DIR="$TMPDIR/target"
fi
mkdir -p "$TMPDIR"
export CLANG_MODULE_CACHE_PATH="$TMPDIR/clang"
export RUST_TEST_THREADS=4 PYTHONDONTWRITEBYTECODE=1
if [[ $# == 0 ]]; then
    python3 oracle/run.py
    python3 oracle/group_lean.py
    python3 oracle/window_replay.py
    python3 oracle/generated.py
    python3 oracle/skip.py
    exec python3 oracle/refusals.py
elif [[ $# == 1 && $1 == seams ]]; then
    exec python3 oracle/seams.py
elif [[ $# == 1 && $1 == generated ]]; then
    exec python3 oracle/generated.py
elif [[ $# == 1 && $1 == profile ]]; then
    exec python3 oracle/generated.py profile
elif [[ $# == 1 && $1 == bench ]]; then
    exec python3 oracle/run.py bench
else
    echo "usage: ./check.sh [build|bench|seams|generated|profile]" >&2
    exit 2
fi
