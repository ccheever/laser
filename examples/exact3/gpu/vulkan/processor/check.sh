#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export PYTHONDONTWRITEBYTECODE=1
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export S="$(cd "$CARGO_TARGET_DIR" && pwd)/vulkan_processor"
mkdir -p "$S"
export TMPDIR="$S"
if [[ ${1:-} == build ]]; then
    unset RUST_TREE
    exec python3 oracle/project.py
fi
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
: "${RUST_TREE:?}"
if [[ ${1:-} == bench ]]; then exec python3 oracle/bench.py; fi
exec python3 oracle/run.py "$@"
