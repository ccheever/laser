#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
if [[ -z "${RUST_TREE:-}" && -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/rust/Cargo.toml" ]]; then
    export RUST_TREE="$LANE_ROOT/rust"
fi
export TMPDIR="$CARGO_TARGET_DIR/webbindings" CARGO_NET_OFFLINE=true CARGO_PROFILE_TEST_DEBUG=0
export CARGO_PROFILE_RELEASE_LTO=false
if [[ "${1:-check}" == constant-bench ]]; then export TMPDIR="$TMPDIR/constant-trial"; fi
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
exec python3 -B oracle/check.py "${1:-check}"
