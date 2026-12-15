#!/bin/bash
set -eu
export TMPDIR="$CARGO_TARGET_DIR/rigid-check/"
mkdir -p "$TMPDIR/sweep"
for file in "$@"; do
    kmutate "$file" --root . --max 12 --timeout 12 --run 'bash oracle/mutant.sh' --out "$TMPDIR/sweep/$file.tsv" || test $? -eq 1
done
