#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
if [[ "${1:-}" != build ]]; then
    export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?set RUST_TREE}/rust}"
    RUST_TREE=$(cd "$RUST_TREE" && pwd -P)
fi
mkdir -p "$CARGO_TARGET_DIR/rigid-check" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd -P)
export LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd -P)
export S="$CARGO_TARGET_DIR/rigid-check"
export TMPDIR="$S/" PYTHONDONTWRITEBYTECODE=1
cd "$(dirname "$0")"
exec python3 oracle/check.py "$@"
