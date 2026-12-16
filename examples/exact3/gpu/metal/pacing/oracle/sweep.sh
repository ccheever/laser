#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
./check.sh replay
export TMPDIR="$CARGO_TARGET_DIR/metal_pacing"
mkdir -p "$TMPDIR/sweep"
cp "$TMPDIR"/{shared,rows,arena_ops,gm_visitors,cases,link}.lsrk "$TMPDIR/sweep/"
cp ./*.lsrk "$TMPDIR/sweep/"
for module in "$@"; do
    root="$TMPDIR/sweep"
    case "$module" in
        gm_pacing_store) python3 oracle/focus.py cell; root="$TMPDIR/sweep-cell" ;;
        gm_pacing_jobs) python3 oracle/focus.py jobs; root="$TMPDIR/sweep-jobs" ;;
    esac
    kmutate "$root/$module.lsrk" --root "$root" --run '"$LASER" test cases.lsrk --json' --out "$TMPDIR/$module.tsv"
done
