#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/ost/mutations"
mkdir -p "$TMPDIR"
for file in path refused account launch run; do
    kmutate "$file.lsrk" --root . --run './check.sh mutant' --max 40 --seed 1 --out "$TMPDIR/$file.tsv"
done
