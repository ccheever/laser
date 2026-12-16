#!/usr/bin/env bash
set -euo pipefail
if [ -n "${LANE_ROOT:-}" ]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?set RUST_TREE}/rust}"
export CARGO_PROFILE_RELEASE_LTO=false
export CARGO_PROFILE_RELEASE_PANIC=unwind
exec python3 oracle/check.py "$@"
