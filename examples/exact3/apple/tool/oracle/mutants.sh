#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
export TMPDIR="${AT_WORK:?}"
if [[ $# == 0 ]]; then set -- append gesture_hooks control_hooks plan; fi
for unit in "$@"; do
    case "$unit" in append|gesture_hooks|control_hooks|plan) ;; *) exit 2 ;; esac
    status=0
    rm -f "$AT_WORK/$unit.tsv"
    runner=replay
    if [[ $unit == plan ]]; then runner=plan; fi
    kmutate "controls/$unit.lsrk" --root . --seed 1 --jobs 1 --max 40 \
        --out "$AT_WORK/$unit.tsv" --run 'if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/'"$runner".py || status=$?
    [[ $status -le 1 && -s "$AT_WORK/$unit.tsv" ]] || exit 2
done
