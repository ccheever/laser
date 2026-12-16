#!/bin/bash
set -eu
if [[ -n ${LANE_ROOT:-} ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
cd "$(dirname "$0")/.."
if [[ ${KS_JOINED_CHECK:-} == 1 ]]; then
    exec python3 -B shapes/oracle/run.py --joined
fi
export TMPDIR="$CARGO_TARGET_DIR/shapes-tmp"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
exec python3 -B shapes/oracle/group.py "$@"
