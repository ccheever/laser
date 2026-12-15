#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export SYMBOL_TYPES="$PWD/../types.lsrk"
export TMPDIR="$CARGO_TARGET_DIR/symbols/mutations"
mkdir -p "$TMPDIR"
for file in "$@"; do
    kmutate "$file.lsrk" --root . --out "$TMPDIR/$file.tsv" --run 'SYMBOL_WORK="$KMUTATE_ROOT/work" bash check.sh replay'
done
