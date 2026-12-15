#!/usr/bin/env bash
if [[ -n "${LANE_ROOT:-}" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -eu
export P2_SNAPSHOTS="${P2_SNAPSHOTS:-$(realpath ../../../base/snapshot)}"
out="${P2_SCRATCH:-${CARGO_TARGET_DIR:?}/planar}/samples"
mkdir -p "$out"
export TMPDIR="$out" P2_SCRATCH="$out/work"
for file in solver/row.lsrk solver/plan/*.lsrk *.lsrk body/*.lsrk ccd/*.lsrk solver/lanes.lsrk; do
    if [[ "$file" = types.lsrk ]]; then continue; fi
    if [[ $# -ne 0 && " $* " != *" $file "* ]]; then continue; fi
    echo "$file"
    limit=4
    if [[ "$file" = solver/row.lsrk ]]; then limit=40; fi
    kmutate "$file" --root . --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; ./check.sh audit' --seed 1 --max "$limit" --out "$out/${file//\//_}.tsv" || [[ $? == 1 && -s "$out/${file//\//_}.tsv" ]]
done
