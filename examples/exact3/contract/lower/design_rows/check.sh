#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?}/rust}"
export CARGO_PROFILE_RELEASE_LTO=false
export CARGO_PROFILE_DEV_DEBUG=0
export PYTHONDONTWRITEBYTECODE=1
if [[ ${1:-} == joined ]]; then exec python3 -B oracle/combined.py; fi
exec python3 -B oracle/check.py "$@"
