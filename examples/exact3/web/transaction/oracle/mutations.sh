#!/usr/bin/env bash
set -euo pipefail
export WEB_TYPES="$(cd .. && pwd)/types.lsrk"
export TX_JOB=-seed
mkdir -p "$TMPDIR/mutations"
status=0
for f in "$@"; do
    rm -f "$TMPDIR/mutations/$f.tsv"
    kmutate "$f.lsrk" --root . --seed 1 --max 4 --run 'bash check.sh probe' --out "$TMPDIR/mutations/$f.tsv" || status=1
done
exit "$status"
