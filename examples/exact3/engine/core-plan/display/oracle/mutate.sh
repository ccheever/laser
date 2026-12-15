#!/usr/bin/env bash
set -u
failed=0
cd "$(dirname "$0")/.."
export DISPLAY_TYPES="$(cd .. && pwd)/types.lsrk"
export TMPDIR="$CARGO_TARGET_DIR"
for path in "$@"; do
  kmutate "$path" --root . --max 6 --seed 1 --jobs 1 --run 'python3 -B oracle/mutation.py native' --out "$CARGO_TARGET_DIR/$path.tsv" || failed=1
done
exit "$failed"
