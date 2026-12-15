#!/usr/bin/env bash
set -eu
if [[ -n "${LANE_ROOT:-}" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
if [[ -n "${LANE_ROOT:-}" ]]; then export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"; fi
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE}}"
if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
    export CARGO_TARGET_DIR="$(mktemp -d)"
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
unset PYTHONOPTIMIZE
cd "$(dirname "$0")"
source oracle/sdk.sh
python3 -B oracle/run.py "$@"
if [[ "$#" == 0 ]]; then python3 -B oracle/boundary.py; fi
