#!/bin/bash
set -eu
cd "$(dirname "$0")"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
export TMPDIR="$CARGO_TARGET_DIR/at-prebuilt"
if [ -z "${RUST_TREE:-}" ] && [ -n "${LANE_ROOT:-}" ]; then export RUST_TREE="$LANE_ROOT/rust"; fi
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py "$@"
