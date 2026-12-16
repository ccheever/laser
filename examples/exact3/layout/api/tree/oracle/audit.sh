#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export TREE_API="$(cd .. && pwd)"
export TREE_AUDIT="$CARGO_TARGET_DIR/tree-audit"
export TMPDIR="$TREE_AUDIT"
mkdir -p "$TREE_AUDIT"
if [ "$#" -eq 0 ]; then
    echo "Supply only the implementation files whose K or vectors changed" >&2
    exit 2
fi
status=0
for file in "$@"; do
    mkdir -p "$TREE_AUDIT/$(dirname "$file")"
    unset TREE_PORTABLE
    if [[ $file == portable.lsrk || $file == undo.lsrk ]]; then export TREE_PORTABLE=1; fi
    echo "$file"
    export TREE_FILE="$file"
    prefix='if [ -n "$TREE_SHELL_ENV" ]; then . "$TREE_SHELL_ENV"; fi; export TMPDIR="$PWD/build"; mkdir -p "$TMPDIR"; python3 -Bu oracle/sweep.py'
    kmutate "$file" --root . --fast "$prefix fast" --run "$prefix full" \
        --seed 5 --max 40 --jobs 2 --timeout 600 --out "$TREE_AUDIT/$file.tsv" || status=1
done
exit "$status"
