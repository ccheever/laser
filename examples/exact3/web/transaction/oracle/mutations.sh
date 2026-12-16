#!/usr/bin/env bash
set -euo pipefail
export WEB_TYPES="${WEB_TYPES:-$(cd .. && pwd)/types.lsrk}"
export TX_JOB="${TX_JOB:-}-seed"
mkdir -p "$TMPDIR/mutations"
status=0
for f in "$@"; do
    rm -f "$TMPDIR/mutations/$f.tsv"
    budget=4
    case "$f" in tx_patch|tx_wake) budget=12 ;; esac
    kmutate "$f.lsrk" --root . --seed 1 --max "$budget" --run 'bash check.sh probe' --out "$TMPDIR/mutations/$f.tsv" || status=1
done
exit "$status"
