#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export S="$CARGO_TARGET_DIR/canvas-painter-run"
mkdir -p "$S"
export TMPDIR="$S" PYTHONDONTWRITEBYTECODE=1 CFLAGS=-ffp-contract=off
if [[ "${1:-}" != build ]]; then
    export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?}/rust}"
    export R="$(cd "$RUST_TREE" && pwd)"
    export RUSTUP_TOOLCHAIN="$(cd "$R" && rustup show active-toolchain | cut -d' ' -f1)"
fi
exec python3 -u oracle/check.py "$@"
