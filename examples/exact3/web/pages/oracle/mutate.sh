#!/usr/bin/env bash
set -eu
for f in *.lsrk; do
    kmutate "$f" --root . --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; ./check.sh replay' --max "${KMUTATE_MAX:-1}" --timeout 2400 --out "$TMPDIR/$f.tsv"
done
