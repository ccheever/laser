#!/usr/bin/env bash
set -euo pipefail
export WEB_TYPES="$(cd .. && pwd)/types.lsrk"
export TX_JOB=-seed
mkdir -p "$TMPDIR/mutations"
status=0
for f in activation_cache navigation plan_ops region_tx spans tx_lazy tx_opt tx_patch tx_wake; do
    kmutate "$f.lsrk" --root . --seed 1 --max 4 --run './check.sh probe' --out "$TMPDIR/mutations/$f.tsv" || status=1
done
exit "$status"
