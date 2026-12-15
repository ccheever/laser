#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
export PUBLICATION_WEB="$(cd .. && pwd)"
export TMPDIR="$CARGO_TARGET_DIR/publication-mutations"
mkdir -p "$TMPDIR"
for unit in "$@"; do
  kmutate "$unit.lsrk" --root . --max "${LIMIT:-10}" --run "python3 -B oracle/mutate.py $unit" --out "$TMPDIR/$unit.tsv" || status=1
done
exit "${status:-0}"
