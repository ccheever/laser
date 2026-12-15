#!/usr/bin/env bash
set -eu
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export TMPDIR="$LANE_ROOT/scratch"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
    export CARGO_HOME="${CARGO_HOME:-$LANE_ROOT/scratch/cargo}"
fi
cd "$(dirname "$0")"
exec python3 -B oracle/run.py "$@"
