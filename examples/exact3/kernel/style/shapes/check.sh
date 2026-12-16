#!/bin/bash
set -eu
if [[ -n ${LANE_ROOT:-} && -z ${LASER:-} ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
if [[ -n ${LANE_ROOT:-} && -z ${RUST_TREE:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
if [[ -z ${RUST_TREE:-} && -n ${EXACT3_BASE:-} ]]; then export RUST_TREE="$EXACT3_BASE"; fi
cd "$(dirname "$0")/.."
if [[ ${KS_JOINED_CHECK:-} == 1 ]]; then
    exec python3 -B shapes/oracle/run.py --joined
fi
if [[ ${1:-} == bench ]]; then
    export CARGO_TARGET_DIR="$CARGO_TARGET_DIR/shapes-bench"
fi
export TMPDIR="$CARGO_TARGET_DIR/shapes-tmp"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
if [[ ${1:-} == sweep ]]; then exec python3 -B shapes/oracle/sweep.py; fi
exec python3 -B shapes/oracle/group.py "$@"
