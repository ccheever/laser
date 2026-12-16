#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $# != 1 ]] || ! grep -Fxq -- "$1.lsrk" join.txt; then
    echo 'Name one changed pacing module without its .lsrk suffix.' >&2
    exit 2
fi
./check.sh replay
export TMPDIR="$CARGO_TARGET_DIR/metal_pacing"
mkdir -p "$TMPDIR/sweep"
cp "$TMPDIR"/{shared,rows,arena_ops,gm_visitors,cases,link}.lsrk "$TMPDIR/sweep/"
cp ./*.lsrk "$TMPDIR/sweep/"
module=$1
root="$TMPDIR/sweep"
case "$module" in
    gm_pacing_store) python3 oracle/focus.py cell; root="$TMPDIR/sweep-cell" ;;
    gm_pacing_jobs) python3 oracle/focus.py jobs; root="$TMPDIR/sweep-jobs" ;;
esac
cp oracle/replay.mjs "$root/"
tests=$(grep -c '^pub fn test_gm_pacing_' "$root/cases.lsrk")
fast='"$LASER" build cases.lsrk --release --target=wasm32 --lean -o replay.wasm && node replay.mjs replay.wasm '"$tests"
cd "$root"
kmutate "$module.lsrk" --root . --fast "$fast" --run '"$LASER" test cases.lsrk --json' \
    --max 40 --jobs 2 --out "$TMPDIR/$module.tsv"
