#!/bin/sh
set -eu
export TMPDIR="$CARGO_TARGET_DIR/account_origin/"
mkdir -p "$TMPDIR"
for file in "$@"; do
    kmutate "$file.lsrk" --root . --run './check.sh replay' --max 40 --seed 417 --out "$TMPDIR/$file.tsv" || test -s "$TMPDIR/$file.tsv"
done
