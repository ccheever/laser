#!/bin/bash
set -euo pipefail
export TREE_VECTORS="$1"
export TMPDIR="$TREE_VECTORS"
here=$(cd "$(dirname "$0")/.." && pwd -P)
cd "$here"
for file in "${@:2}"; do
    echo "$file"
    export TREE_TARGET="$file"
    kmutate "$file" --root . --run 'python3 oracle/fault.py' --seed 1 --max 8 --jobs 1 --timeout 180 --out "$TREE_VECTORS/$file.tsv" || test -s "$TREE_VECTORS/$file.tsv"
done
