#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
export TMPDIR="${CARGO_TARGET_DIR:?}/aim"
mkdir -p "$TMPDIR"
for file in "$@"; do
  kmutate "$file" --root . --max 40 --jobs 1 --timeout 45 --out "$TMPDIR/$file.tsv" --run 'if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; ./check.sh replay' || status=$?
done
exit "${status:-0}"
