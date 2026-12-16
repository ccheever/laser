#!/usr/bin/env bash
set -euo pipefail
if [[ -f ${LANE_ROOT:-}/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/ledger-sweep"
mkdir -p "$TMPDIR" oracle/sweeps
export LEDGER_CORPUS="$(cd .. && pwd)"
export PYTHONPATH="$LEDGER_CORPUS/oracle"
status=0
for item in "$@"; do
    cmd="cd \"\$LEDGER_CORPUS\" && python3 -B ledger/oracle/sweep.py $item"
    dst="$TMPDIR/$item.tsv"
    rm -f "$dst"
    kmutate "$item.lsrk" --root . --max 40 --jobs 2 --seed 1 --out "$dst" \
        --fast "$cmd fast" --run "$cmd all" || { test -s "$dst" || exit 1; status=1; }
    cp "$dst" "oracle/sweeps/$item.tsv"
    (cd .. && python3 -B ledger/oracle/provenance.py record "$item")
done
exit "$status"
