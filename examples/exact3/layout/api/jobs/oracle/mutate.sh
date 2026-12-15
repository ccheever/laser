#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -u
export LA_API=$(cd .. && pwd)
export TMPDIR="$CARGO_TARGET_DIR/layout-jobs"
mkdir -p "$TMPDIR"
for file in "$@"; do
    export LA_FAULT="$file"
    result="$TMPDIR/$file.tsv"
    rm -f "$result"
    kmutate "$file" --root . --run './check.sh test' --out "$result" || [[ -s "$result" ]]
    [[ $(wc -l < "$result") -eq 41 ]]
done
