#!/usr/bin/env bash
set -eu
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")/.."
export DR_PARENT="$(cd .. && pwd)" RUST_TREE="${RUST_TREE:-${LANE_ROOT:?}/rust}" TMPDIR="$CARGO_TARGET_DIR/design_rows"
for file in "$@"; do
  export DR_FILE="$file"
  kmutate "$file.lsrk" --root . --max 8 --seed 71 --out "$TMPDIR/$file.tsv" --run 'if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutant.py'
done
