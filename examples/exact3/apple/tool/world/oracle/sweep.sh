#!/bin/bash
set -eu
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/world-mutations"
mkdir -p "$TMPDIR" oracle/sweeps
for f in "$@"; do
    kmutate "$f.lsrk" --root . --seed 17 --max "${WORLD_FAULTS:-4}" --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; ./check.sh replay' --out "oracle/sweeps/$f.tsv" || { test -s "oracle/sweeps/$f.tsv" && grep -q SURVIVED "oracle/sweeps/$f.tsv" || exit 1; }
    python3 -B oracle/controls/sweep_identity.py "$f"
done
