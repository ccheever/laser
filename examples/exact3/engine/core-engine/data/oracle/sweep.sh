#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -euo pipefail
cd "$(dirname "$0")/.."
source ../oracle/env.sh
export CE_ENGINE=$(cd .. && pwd)
export TMPDIR="$CARGO_TARGET_DIR/ce-data-mutations"
mkdir -p "$TMPDIR"
for f in "$@"; do
    export CE_SUBJECT=$f
    export TMPDIR="$CARGO_TARGET_DIR/ce-data-mutations-$f"
    mkdir -p "$TMPDIR"
    ledger=$(mktemp "$TMPDIR/sweep.XXXXXXXX")
    kmutate "$f.lsrk" --root . --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/check.py mutant' --out "$ledger" || status=$?
    grep -Fq "$f.lsrk" "$ledger"
    cp "$ledger" "oracle/$f-mutations.tsv"
    python3 -B oracle/pin.py "$f"
done
exit ${status:-0}
