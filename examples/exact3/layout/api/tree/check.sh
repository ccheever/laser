#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
set -u
cd "$(dirname "$0")"
export TMPDIR="$CARGO_TARGET_DIR/layout-tree"
mkdir -p "$TMPDIR"
exec python3 -Bu oracle/run_tree.py "$@"
