#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
export WEB_TYPES="$PWD/../types.lsrk" TMPDIR="$CARGO_TARGET_DIR/regions-tmp"
mkdir -p "$TMPDIR"
code=0
if [[ $# == 0 ]]; then set -- *.lsrk; fi
for src in "$@"; do
    echo "$src"
    kmutate "$src" --root . --max 12 --seed 41 --out "$TMPDIR/$src.tsv" --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; ./check.sh replay' || code=1
done
exit "$code"
