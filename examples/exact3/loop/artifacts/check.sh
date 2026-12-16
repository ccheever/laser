#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="$CARGO_TARGET_DIR/artifacts/tmp"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
if [[ $(uname -s) == Darwin ]]; then export CCC_OVERRIDE_OPTIONS="#x-fuse-ld=lld"; fi
python3 -B oracle/check.py "$@"
if [[ ${1:-check} == check || ${1:-} == summarize ]]; then
  python3 -B oracle/children/replay.py
  python3 -B oracle/children/dispatch.py --record
  python3 -B oracle/overflow/check.py
fi
