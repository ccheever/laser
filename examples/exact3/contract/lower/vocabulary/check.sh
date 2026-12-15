#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
cd "$(dirname "$0")"
export CARGO_PROFILE_RELEASE_LTO=false
if [[ ${1:-} == sweep ]]; then
    exec python3 -B oracle/sweep.py
fi
exec python3 -B oracle/check.py "$@"
