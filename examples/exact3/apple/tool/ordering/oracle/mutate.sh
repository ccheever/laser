#!/usr/bin/env bash
set -eu
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
export TMPDIR="$CARGO_TARGET_DIR/ordering"
for unit; do
    status=0
    kmutate "$unit.lsrk" --root . --max 12 --jobs 1 --seed 1 --out "$TMPDIR/$unit.tsv" --run 'if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; ORDER_WORK="$KMUTATE_ROOT/work" ./check.sh mutant' || status=$?
    [[ $status -le 1 && -s "$TMPDIR/$unit.tsv" ]] || exit 2
done
