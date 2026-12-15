#!/usr/bin/env bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}"
export CARGO_NET_OFFLINE=true
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="$CARGO_TARGET_DIR/surfaces"
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py "$@"
