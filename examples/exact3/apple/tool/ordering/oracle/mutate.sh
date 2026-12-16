#!/usr/bin/env bash
set -eu
target=${CARGO_TARGET_DIR:?}
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
export TMPDIR="$target/ordering"
if [[ -n ${AT_SDKROOT:-} ]]; then export SDKROOT="$AT_SDKROOT"; fi
for unit; do
    status=0
    limit=12
    if [[ $unit == map ]]; then limit=24; fi
    kmutate "$unit.lsrk" --root . --max "$limit" --jobs 1 --seed 1 --out "$TMPDIR/$unit.tsv" --run 'if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; ulimit -t 45; python3 -B oracle/mutant.py' || status=$?
    [[ $status -le 1 && -s "$TMPDIR/$unit.tsv" ]] || exit 2
done
