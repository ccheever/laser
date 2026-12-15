#!/usr/bin/env bash
set -eu
if [[ -f "${LANE_ROOT:-}/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/session-mutations"
mkdir -p "$TMPDIR"
for name in "$@"; do
    kmutate "$name.lsrk" --root . --run "bash oracle/replay.sh $name" --out "$TMPDIR/$name.tsv"
done
