#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then
    if [[ -z ${LASER:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
export CARGO_PROFILE_RELEASE_LTO=false
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
