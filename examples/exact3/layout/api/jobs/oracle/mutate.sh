#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -u
export LA_API=$(cd .. && pwd)
export TMPDIR="$CARGO_TARGET_DIR/layout-jobs"
mkdir -p "$TMPDIR"
for file in "$@"; do
    kmutate "$file" --root . --run './check.sh test' --out "$TMPDIR/$file.tsv" || [[ -s "$TMPDIR/$file.tsv" ]]
done
