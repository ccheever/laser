#!/usr/bin/env bash
set -eo pipefail
if [[ -f ${LANE_ROOT:-}/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")/.."
export TREE_API="$(cd .. && pwd)"
export TREE_AUDIT="$CARGO_TARGET_DIR/tree-audit"
export TMPDIR="$TREE_AUDIT"
mkdir -p "$TREE_AUDIT"
status=0
for file in ${@:-$(cat SOURCES)}; do
    echo "$file"
    export TREE_AUDIT_COMMAND="oracle/run_tree.py audit"
    if [[ $file == undo.lsrk ]]; then export TREE_AUDIT_COMMAND="oracle/limits.py"; fi
    kmutate "$file" --root . --run 'if [ -f "$LANE_ROOT/lane-env.sh" ]; then . "$LANE_ROOT/lane-env.sh"; fi; export TMPDIR="$PWD"; python3 -Bu $TREE_AUDIT_COMMAND' --max "${TREE_FAULTS:-1}" --jobs 1 --out "$TREE_AUDIT/$file.tsv" || status=1
done
exit "$status"
