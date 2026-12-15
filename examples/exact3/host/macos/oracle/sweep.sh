#!/usr/bin/env bash
set -eu
source oracle/sdk.sh
for file in "$@"; do
    kmutate "$file.lsrk" --root . --run "python3 -B oracle/sweep.py $file" --out "$TMPDIR/$file.tsv"
done
