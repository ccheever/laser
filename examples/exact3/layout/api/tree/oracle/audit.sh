#!/usr/bin/env bash
set -eo pipefail
cd "$(dirname "$0")/.."
export TREE_API="$(cd .. && pwd)"
export TREE_AUDIT="$CARGO_TARGET_DIR/tree-audit"
export TMPDIR="$TREE_AUDIT"
mkdir -p "$TREE_AUDIT"
status=0
if [ "$#" -eq 0 ]; then
    set -- $(cat SOURCES) session.lsrk provider.lsrk journal.lsrk pages.lsrk calcs.lsrk transactions.lsrk debug.lsrk oracle/adapter/*.lsrk
fi
for file in "$@"; do
    mkdir -p "$TREE_AUDIT/$(dirname "$file")"
    unset TREE_PORTABLE
    if [[ $file == portable.lsrk || $file == undo.lsrk ]]; then export TREE_PORTABLE=1; fi
    echo "$file"
    export TREE_AUDIT_COMMAND="oracle/run_tree.py audit"
    kmutate "$file" --root . --run 'if [ -n "$TREE_SHELL_ENV" ]; then . "$TREE_SHELL_ENV"; fi; export TMPDIR="$PWD/build"; mkdir -p "$TMPDIR"; python3 -Bu $TREE_AUDIT_COMMAND' --seed "${TREE_SEED:-5}" --max "${TREE_FAULTS:-2}" --jobs "${TREE_JOBS:-2}" --out "$TREE_AUDIT/$file.tsv" || status=1
done
exit "$status"
