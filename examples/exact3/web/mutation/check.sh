#!/usr/bin/env bash
set -eu
if [[ -n "${LANE_ROOT:-}" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "${BASH_SOURCE[0]}")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-}/rust}"
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_NET_OFFLINE=true CARGO_PROFILE_RELEASE_LTO=false RUST_TEST_THREADS=2
export TMPDIR="$CARGO_TARGET_DIR/webmutation"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
python3 -B oracle/check.py "$@"
