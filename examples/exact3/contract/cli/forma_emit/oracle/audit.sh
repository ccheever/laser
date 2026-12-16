#!/usr/bin/env bash
set -eu
if [ -n "${LANE_ROOT:-}" ]; then
    source "$LANE_ROOT/lane-env.sh"
fi
cd "$(dirname "$0")/.."
export FE_SHARED="$(cd .. && pwd)"
export TMPDIR="$CARGO_TARGET_DIR/emit-audit"
mkdir -p "$TMPDIR"
# Bound a divergent mutated loop on each arm, including native children.
ulimit -t 60
status=0
if [ "${1:-names}" = names ]; then
    kmutate names.lsrk --root . --seed 1 --max 40 --run \
  'if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; ./check.sh names' \
  --out "$TMPDIR/names.tsv" || status=1
fi
while read -r file group; do
    if [ -n "${1:-}" ] && [ "$1" != "$file" ]; then continue; fi
    kmutate "$file.lsrk" --root . --seed 1 --max "${FE_SAMPLE:-5}" --run \
      "if [ -n \"\${LANE_ROOT:-}\" ]; then . \"\$LANE_ROOT/lane-env.sh\"; fi; ./check.sh replay $group" \
      --out "$TMPDIR/$file.tsv" || status=1
done <<'CASES'
generate generate
admit generate
export export
import import
css css
arguments arguments
writer generate
markers css
plan plan
projection generate
cascade css
cascade_rows css
wire css
sources plan
sort plan
walk plan
commit export
app_design seams
admission seams
CASES
exit "$status"
