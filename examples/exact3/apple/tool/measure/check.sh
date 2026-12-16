#!/usr/bin/env bash
set -euo pipefail
target=${CARGO_TARGET_DIR:-}
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
if [[ -n "$target" ]]; then export CARGO_TARGET_DIR="$target"; fi
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-}/rust}"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_NET_OFFLINE=true
export TMPDIR="$CARGO_TARGET_DIR/measure/tmp"
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py "$@"
