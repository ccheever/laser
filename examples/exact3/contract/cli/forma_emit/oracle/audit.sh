#!/usr/bin/env bash
set -eu
if [ -n "${LANE_ROOT:-}" ]; then
    source "$LANE_ROOT/lane-env.sh"
fi
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/emit-audit"
mkdir -p "$TMPDIR"
status=0
while read -r file group; do
    kmutate "$file.lsrk" --root . --seed 1 --max 5 --run \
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
CASES
exit "$status"
