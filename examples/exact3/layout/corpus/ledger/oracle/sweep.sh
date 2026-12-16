#!/usr/bin/env bash
set -eo pipefail
if [[ -f ${LANE_ROOT:-}/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")/.."
export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
export TMPDIR="$CARGO_TARGET_DIR/ledger-sweep"
mkdir -p "$TMPDIR"
export LEDGER_CORPUS="$(cd .. && pwd)"
export PYTHONPATH="$LEDGER_CORPUS/oracle"
status=0
for item in "$@"; do
    kmutate "$item.lsrk" --root . --max 2 --seed 1 --out "$TMPDIR/$item.tsv" --run "cd \"\$LEDGER_CORPUS\" && python3 -B ledger/oracle/sweep.py $item.lsrk" || status=1
done
exit "$status"
