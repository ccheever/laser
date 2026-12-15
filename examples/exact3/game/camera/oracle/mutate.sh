#!/usr/bin/env bash
set -eu
export CAM_REFERENCE="$1"
shift
mkdir -p "$CAM_REFERENCE/mutations"
result=0
# A survivor makes kmutate exit 1. Only a fresh full report can establish
# whether that change is an already documented equivalent.
review=0
if [[ "$#" -eq 14 ]]; then review=1; fi
for path in "$@"; do
    report="$CAM_REFERENCE/mutations/$path.tsv"
    : > "$report"
    kmutate "$path" --max 8 --seed 1 --jobs "${CAM_JOBS:-2}" --root . --out "$report" \
      --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; bash oracle/mutant.sh' || {
        [[ $? -eq 1 && -s "$report" ]] || exit 1
        result=1
    }
done
if [[ "$review" == 1 ]]; then
    python3 oracle/audit.py "$CAM_REFERENCE/mutations"
else
    exit "$result"
fi
