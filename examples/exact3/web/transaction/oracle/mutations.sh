#!/usr/bin/env bash
set -euo pipefail
export WEB_TYPES="$(cd .. && pwd)/types.lsrk"
export TX_JOB=-mut
mkdir -p "$TMPDIR/mutations"
status=0
for f in ${TX_FILES:-activation_cache spans tx_patch tx_wake tx_lazy region_tx tx_opt}; do
    kmutate "$f.lsrk" --root . --seed 1 --max 4 --run './check.sh probe' --out "$TMPDIR/mutations/$f.tsv" || status=1
done
exit "$status"
