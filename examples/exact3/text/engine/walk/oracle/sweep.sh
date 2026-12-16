#!/bin/bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
export WALK_SUPPORT="$(cd ../oracle && pwd)"
export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
export TMPDIR="$CARGO_TARGET_DIR/walk-sweep"
mkdir -p "$TMPDIR" sweeps
for file in "$@"; do
    export WALK_ARENA="$file"
    result="$TMPDIR/$file.tsv"
    if [[ -f "$result" ]]; then unlink "$result"; fi
    kmutate "$file.lsrk" --root . --jobs 2 --seed 1 --max 40 --timeout 120 \
        --run 'if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 oracle/mutant.py' \
        --out "$result" || test -s "$result"
    cp "$result" "sweeps/$file.tsv"
done
