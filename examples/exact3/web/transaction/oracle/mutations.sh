#!/usr/bin/env bash
set -euo pipefail
export WEB_TYPES="${WEB_TYPES:-$(cd .. && pwd)/types.lsrk}"
mkdir -p "$TMPDIR/mutations"
for f in "$@"; do
    rm -f "$TMPDIR/mutations/$f.tsv"
    kmutate "$f.lsrk" --root . --seed 1 --max 40 --jobs 2 \
        --fast "bash oracle/mutant.sh $f" --run 'bash oracle/mutant.sh' \
        --out "$TMPDIR/mutations/$f.tsv"
done
