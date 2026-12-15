#!/usr/bin/env bash
set -eu
for file in "$@"; do
    kmutate "$file.lsrk" --root . --run 'python3 -B oracle/link_sweep.py' --out "$TMPDIR/$file.tsv"
done
