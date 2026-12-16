#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
: "${RUST_TREE:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}" "${LASER:?}" "${LASER_LEAN_CHECK:?}"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_TEST_DEBUG=0
export TMPDIR="$CARGO_TARGET_DIR/gate/tmp"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
python3 -B oracle/check.py "$@"
if [[ $# -eq 0 ]]; then
    python3 -B oracle/guards.py
fi
