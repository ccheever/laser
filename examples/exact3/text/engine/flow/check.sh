#!/bin/bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
    export TMPDIR="$LANE_ROOT/scratch/flow"
else
    export TMPDIR="${CARGO_TARGET_DIR:?}/exact-text-flow"
fi
if [[ -n "${ENGINE_SCRATCH:-}" ]]; then
    export TMPDIR="$ENGINE_SCRATCH/flow"
    export LASER_CACHE_DIR="$TMPDIR/cache" CARGO_TARGET_DIR="$TMPDIR/target"
fi
if [[ ${1:-} == konly ]]; then
    export TMPDIR="$TMPDIR/konly"
elif [[ ${1:-} == large ]]; then
    export TMPDIR="$TMPDIR/large"
elif [[ ${1:-} == generated ]]; then
    export TMPDIR="$TMPDIR/generated"
elif [[ ${1:-} == join ]]; then
    export TMPDIR="$TMPDIR/join"
    export CARGO_TARGET_DIR="$TMPDIR/target"
fi
mkdir -p "$TMPDIR"
export CLANG_MODULE_CACHE_PATH="$TMPDIR/clang"
export PYTHONDONTWRITEBYTECODE=1
export RUST_TEST_THREADS=2
cd "$(dirname "$0")"
if [[ $# == 0 || ${1:-} == konly ]]; then
    python3 oracle/mapped.py
fi
if [[ ${1:-} == konly ]]; then
    exec python3 oracle/konly.py
fi
: "${RUST_TREE:?Set RUST_TREE to the pinned Exact3 checkout}"
if [[ $# == 0 ]]; then
    python3 oracle/native_sample.py verify
    python3 oracle/guards.py
    mkdir -p "$TMPDIR/generated"
    TMPDIR="$TMPDIR/generated" python3 oracle/generated.py
    TMPDIR="$TMPDIR/generated" python3 oracle/endpoint_checks.py
elif [[ $1 == large ]]; then
    exec python3 oracle/generated.py large
elif [[ $1 == sweep ]]; then
    exec python3 oracle/native_sample.py "${@:2}"
elif [[ $1 == generated || $1 == join || $1 == recheck ]]; then
    exec python3 "oracle/$1.py" "${@:2}"
fi
exec python3 oracle/check.py "$@"
