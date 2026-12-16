#!/usr/bin/env bash
set -euo pipefail
ulimit -c 0
cd "$(dirname "$0")"
group=${PWD##*/}
cd ..
if [[ ${1:-} != k && ${1:-} != mutate && ${1:-} != replay ]]; then
    export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?set RUST_TREE}/rust}"
fi
export TMPDIR="$CARGO_TARGET_DIR/dt/tmp"
mkdir -p "$TMPDIR"
exec python3 -B oracle/group.py "$group" "$@"
