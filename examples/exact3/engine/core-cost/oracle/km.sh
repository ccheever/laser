#!/usr/bin/env bash
set -eu
if [[ -f ${LANE_ROOT:-.}/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
for f in "$@"; do
    cmd='if [ -f "${LANE_ROOT:-.}/lane-env.sh" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 oracle/mutate.py'
    kmutate "$f" --root . --max "${KM_MAX:-8}" --out "$CC_WORK/$f.tsv" --run "$cmd $f" || { test -s "$CC_WORK/$f.tsv" && grep -q SURVIVED "$CC_WORK/$f.tsv"; }
done
