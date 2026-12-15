#!/bin/bash
set -eu
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh && -z ${RUST_TREE:-} ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="$LANE_ROOT/rust"
fi
cd "$(dirname "$0")"
export TMPDIR="$CARGO_TARGET_DIR/delivery/tmp"
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py "$@"
