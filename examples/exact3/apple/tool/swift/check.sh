#!/usr/bin/env bash
set -eu
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-}/rust}"
export TMPDIR="$CARGO_TARGET_DIR/swift"
mkdir -p "$TMPDIR"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
exec python3 -B oracle/check.py "$@"
