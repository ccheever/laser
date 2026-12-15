#!/usr/bin/env bash
set -eu
if [[ -f ${LANE_ROOT:-.}/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
for f in "$@"; do
    cmd='if [ -f "${LANE_ROOT:-.}/lane-env.sh" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 oracle/mutate.py'
    limit=8
    case "$f" in grid.lsrk|sources.lsrk|build.lsrk|launch.lsrk|examples.lsrk|option.lsrk|judge.lsrk|verdict.lsrk|phases.lsrk|rows.lsrk) limit=40 ;; esac
    kmutate "$f" --root . --jobs 2 --max "${KM_MAX:-$limit}" --out "$CC_WORK/$f.tsv" --run "$cmd $f" || { test -s "$CC_WORK/$f.tsv" && grep -q SURVIVED "$CC_WORK/$f.tsv"; }
done
