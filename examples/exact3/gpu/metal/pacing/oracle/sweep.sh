#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
./check.sh replay
export TMPDIR="$CARGO_TARGET_DIR/metal_pacing"
mkdir -p "$TMPDIR/sweep"
cp "$TMPDIR"/{shared,rows,gm_visitors,cases,link}.lsrk "$TMPDIR/sweep/"
cp ./*.lsrk "$TMPDIR/sweep/"
for module in "$@"; do
    kmutate "$TMPDIR/sweep/$module.lsrk" --root "$TMPDIR/sweep" --run '"$LASER" test cases.lsrk --json' --out "$TMPDIR/$module.tsv"
done
