#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="$CARGO_TARGET_DIR/queue/tmp"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
python3 -B oracle/check.py "$@"
