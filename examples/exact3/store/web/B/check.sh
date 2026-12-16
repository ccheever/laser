#!/usr/bin/env bash
set -euo pipefail
if [[ -f ${LANE_ROOT:-}/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?Set RUST_TREE}}"
export TMPDIR="$CARGO_TARGET_DIR/rows-check"
mkdir -p "$TMPDIR"
export CARGO_PROFILE_RELEASE_LTO=false
exec python3 -B oracle/check.py "$@"
