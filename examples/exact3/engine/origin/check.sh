#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export PYTHONDONTWRITEBYTECODE=1
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd)"
export TMPDIR="$CARGO_TARGET_DIR/engine-origin"
mkdir -p "$TMPDIR"
if [[ -n ${RUST_TREE:-} ]]; then export RUST_TREE="$(cd "$RUST_TREE" && pwd)"; fi
cd "$(dirname "$0")"
if [[ ${1:-} == controls || ${1:-} == all ]]; then
    python3 -u oracle/controls.py
    if [[ $1 == controls ]]; then exit 0; fi
fi
exec python3 -u oracle/check.py "$@"
