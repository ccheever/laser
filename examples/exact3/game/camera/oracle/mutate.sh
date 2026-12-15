#!/usr/bin/env bash
set -eu
export CAM_REFERENCE="$1"
shift
mkdir -p "$CAM_REFERENCE/mutations"
result=0
for path in "$@"; do
    kmutate "$path" --max 8 --seed 1 --jobs "${CAM_JOBS:-2}" --root . --out "$CAM_REFERENCE/mutations/$path.tsv" \
      --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; bash oracle/mutant.sh' || result=1
done
exit "$result"
