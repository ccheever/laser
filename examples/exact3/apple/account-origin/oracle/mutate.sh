#!/bin/sh
set -eu
export TMPDIR="$CARGO_TARGET_DIR/account_origin/"
mkdir -p "$TMPDIR"
for file in "$@"; do
    cmd='./check.sh replay'
    case "$file" in host|startup|view) cmd="python3 -B oracle/focused.py $file";; esac
    rm -f "$TMPDIR/$file.tsv"
    kmutate "$file.lsrk" --root . --run "$cmd" --max 40 --seed 417 --out "$TMPDIR/$file.tsv" || test -s "$TMPDIR/$file.tsv"
done
