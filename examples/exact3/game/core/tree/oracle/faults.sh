#!/bin/bash
# Seed kmutate faults into each named implementation file and replay the
# committed Rust vectors against every copy (oracle/replay.py). Results
# go to $OUT as <file>.tsv. Needs LASER and kmutate on PATH.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd -P)
export TREE_CORE="$(dirname "$here")"
out="${OUT:?set OUT to a directory for the results}"
mkdir -p "$out"
for file in "$@"; do
    kmutate "$here/$file" --root "$here" --run 'python3 oracle/replay.py' --seed 1 \
        --max "${MAX:-30}" --jobs "${JOBS:-2}" --timeout 900 --out "$out/$(echo "$file" | tr / _).tsv"
done
