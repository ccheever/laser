#!/usr/bin/env bash
set -u
status=0
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/ce-inspect" CE_TYPES="$PWD/../types.lsrk" CE_WASM="$PWD/../oracle/wasm_test.js" LEAN_NUM_THREADS=2
mkdir -p "$TMPDIR"
for group in "$@"; do
    kmutate "$group.lsrk" --root . --run "python3 -B oracle/mutate.py $group" --out "$TMPDIR/$group.tsv" || status=1
done
exit "$status"
