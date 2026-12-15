#!/usr/bin/env bash
set -euo pipefail
export CORE="$(cd "$(dirname "$0")" && pwd)"
cd "$CORE"
export PYTHONDONTWRITEBYTECODE=1 PYTHONUNBUFFERED=1
: "${LASER:?Set LASER}" "${LASER_LEAN_CHECK:?Set LASER_LEAN_CHECK}"
: "${CARGO_TARGET_DIR:?Set CARGO_TARGET_DIR}" "${LASER_CACHE_DIR:?Set LASER_CACHE_DIR}"
export TMPDIR="$CARGO_TARGET_DIR/core-work"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
if [[ $# == 1 && $1 == build ]]; then exec python3 oracle/join.py; fi
export RUST_TREE="${RUST_TREE:-$CORE/../../../../../rust}"
export RUST_TREE="$(cd "$RUST_TREE" && pwd)"
if [[ $# == 1 && $1 == bench ]]; then
    echo "sticky-window-1024"
    exec bash oracle/bench.sh
fi
if [[ $# != 0 ]]; then echo "usage: ./check.sh [build|bench]" >&2; exit 2; fi
exec python3 oracle/check.py
