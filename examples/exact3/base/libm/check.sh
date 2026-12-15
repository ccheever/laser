#!/bin/sh
set -eu
cd "$(dirname "$0")"
if [ "${1:-}" != platform ]; then
    export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE}}"
fi
export PYTHONDONTWRITEBYTECODE=1 PYTHONOPTIMIZE=0
if [ -z "${CARGO_TARGET_DIR:-}" ]; then
    scratch=$(mktemp -d "${TMPDIR:-/tmp}/scalar_XXXXXXXX")
    export CARGO_TARGET_DIR="$scratch/target"
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$(dirname "$CARGO_TARGET_DIR")/laser-cache}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
if [ "${1:-}" = full ]; then
    logs=$(mktemp -d "$(dirname "$CARGO_TARGET_DIR")/scalar_logs_XXXXXXXX")
    echo "$logs"
    python3 oracle/run.py check
    python3 oracle/run.py bench
    python3 oracle/run.py pilot 65536 > "$logs/pilot" 2>&1
    python3 oracle/run.py volume 200000000 > "$logs/volume" 2>&1
    exec python3 oracle/volume.py "$logs/pilot" "$logs/volume"
fi
exec python3 oracle/run.py "$@"
