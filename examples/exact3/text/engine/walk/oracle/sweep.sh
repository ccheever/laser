#!/bin/bash
set -euo pipefail
export WALK_SUPPORT="$(cd ../oracle && pwd)"
export TMPDIR="$CARGO_TARGET_DIR/walk-sweep"
mkdir -p "$TMPDIR" sweeps
for file in "$@"; do
    export WALK_ARENA="$file"
    result="$TMPDIR/$file.tsv"
    if [[ -f "$result" ]]; then unlink "$result"; fi
    kmutate "$file.lsrk" --root . --jobs 2 --seed 1 --max 40 --timeout 120 \
        --fast 'python3 oracle/mutant.py fast' --run 'python3 oracle/mutant.py native' \
        --out "$result" || test -s "$result"
    cp "$result" "sweeps/$file.tsv"
done
