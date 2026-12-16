#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PUBLICATION_WEB="$(cd .. && pwd)"
export TMPDIR="$CARGO_TARGET_DIR/publication-mutations"
mkdir -p "$TMPDIR"
limit=${LIMIT:-40}
(( limit >= 1 && limit <= 40 ))
for unit in "$@"; do
  # kmutate makes a separate copy for every fault. Keep the joined unit,
  # ABI and test binary there so that two jobs cannot read each other's K.
  stage='mkdir -p "$KMUTATE_ROOT/work" && export TMPDIR="$KMUTATE_ROOT/work" && '
  kmutate "$unit.lsrk" --root . --max "$limit" --jobs 2 \
    --fast "${stage}PUBLICATION_FAST=1 python3 -B oracle/mutate.py $unit" \
    --run "${stage}python3 -B oracle/mutate.py $unit" \
    --out "$TMPDIR/$unit.tsv" || status=1
done
exit "${status:-0}"
