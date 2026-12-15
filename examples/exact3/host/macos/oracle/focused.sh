#!/usr/bin/env bash
set -u
source oracle/sdk.sh
for file in "$@"; do
    kmutate "$file.lsrk" --max 8 --root . --run "python3 -B oracle/focused.py $file" --out "$TMPDIR/$file.tsv"
done
