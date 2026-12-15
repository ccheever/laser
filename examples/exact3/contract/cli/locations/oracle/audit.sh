#!/usr/bin/env bash
set -eu
if [ -n "${LANE_ROOT:-}" ]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/locations"
mkdir -p "$TMPDIR"
failed=0
for f in "${@:-}"; do
    test -n "$f" || continue
    name=$(basename "$f" .lsrk)
    kmutate "$f" --root . --max "${SAMPLE:-4}" --seed 1 --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; ./check.sh replay' --out "$TMPDIR/$name.tsv" || failed=1
done
exit "$failed"
