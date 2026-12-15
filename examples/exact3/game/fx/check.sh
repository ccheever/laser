#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
case "${1:-}" in
    build|reading) ;;
    *) : "${RUST_TREE:?Set RUST_TREE to the Exact3 checkout}" ;;
esac
export CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="${FX_WORK:-$CARGO_TARGET_DIR/fx-work}" PYTHONDONTWRITEBYTECODE=1
if [[ ${1:-} == bench ]]; then export TMPDIR="$CARGO_TARGET_DIR/fx-bench"; fi
if [[ ${1:-} == reading ]]; then export TMPDIR="$CARGO_TARGET_DIR/fx-reading"; fi
mkdir -p "$TMPDIR"
exec python3 oracle/run.py "$@"
