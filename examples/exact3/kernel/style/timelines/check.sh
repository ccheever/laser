#!/bin/bash
set -eu
cd "$(dirname "$0")/.."
if [[ ${KS_JOINED_CHECK:-} == 1 ]]; then
    exec python3 -B timelines/oracle/run.py --joined
fi
if [[ ${1:-} == slice ]]; then
    export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
    export TMPDIR="$CARGO_TARGET_DIR/timelines-tmp"
    mkdir -p "$TMPDIR"
    exec python3 -B timelines/oracle/slice.py
fi
export KS_GROUP=timelines
exec ./check.sh "$@"
