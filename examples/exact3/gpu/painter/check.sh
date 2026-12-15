#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
: "${LASER:?Set LASER}" "${LASER_LEAN_CHECK:?Set LASER_LEAN_CHECK}"
: "${LASER_CACHE_DIR:?Set LASER_CACHE_DIR}" "${CARGO_TARGET_DIR:?Set CARGO_TARGET_DIR}"
: "${RUST_TREE:?Set RUST_TREE to the pinned Exact3 tree}"
export S="$CARGO_TARGET_DIR/gp-oracle" R="$RUST_TREE/gpu/painter"
mkdir -p "$S" "$LASER_CACHE_DIR"
export TMPDIR="$S" PYTHONDONTWRITEBYTECODE=1 PYTHONUNBUFFERED=1
export CFLAGS="-ffp-contract=off"
export CARGO_PROFILE_RELEASE_LTO=false
exec python3 oracle/check.py "$@"
