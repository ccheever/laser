#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then
    # Preserve caller-selected build and reference locations.
    if [[ -z ${LASER:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
    if [[ ${1:-} != k-only ]]; then export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"; fi
fi
export CARGO_PROFILE_RELEASE_LTO=false
export PYTHONDONTWRITEBYTECODE=1
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
