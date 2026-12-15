#!/usr/bin/env bash
set -eu
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "${BASH_SOURCE[0]}")/.."
export DR_PARENT="$(cd .. && pwd)" TMPDIR="$CARGO_TARGET_DIR/design_rows"
mkdir -p "$TMPDIR"
for file in "$@"; do
  export DR_FILE="$file"
  kmutate "$file.lsrk" --root . --max 8 --seed 71 --out "$TMPDIR/$file.tsv" --run 'if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutant.py'
done
