#!/usr/bin/env bash
set -eu
export WEB_MUTATE="$PWD/oracle/mutant.py"
mkdir -p "$TMPDIR/audit"
cp ./*.lsrk "$TMPDIR/audit/"
for file in "$@"; do
    kmutate "$TMPDIR/audit/$file.lsrk" --root "$TMPDIR/audit" --seed 41 --out "$TMPDIR/$file.tsv" --jobs 1 --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B "$WEB_MUTATE"' >"$TMPDIR/$file.log" 2>&1 || cat "$TMPDIR/$file.log"
done
