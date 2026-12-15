#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?}/rust}"
export TMPDIR="$(dirname "${CARGO_TARGET_DIR:?}")"
export PYTHONDONTWRITEBYTECODE=1 CFLAGS=-ffp-contract=off
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}"
export RUSTUP_TOOLCHAIN="$(cd "$RUST_TREE" && rustup show active-toolchain | cut -d" " -f1)"
exec python3 -u oracle/check.py "$@"
