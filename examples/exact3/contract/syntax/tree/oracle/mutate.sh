#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${KMUTATE_ROOT:-} ]]; then
    # The copied checkout owns all tree definitions and replay inputs.
    cat "$TREE_BASE" $(cat sources.txt) tests.lsrk oracle/vectors.lsrk > checks.lsrk
    if python3 -B oracle/trial.py; then
        if "$LASER" test trial.lsrk > trial.log 2>&1; then exit 0; fi
        if grep -q 'FAIL test_cs_tree_' trial.log; then exit 1; fi
    fi
    # Fall back to the full join on unexpected slicing or build failures.
    "$LASER" test checks.lsrk
    exit
fi
export TREE_BASE="$PWD/syntax.lsrk"
cd "$group_src"
result=0
for file in ${TREE_FILES:-$(cat sources.txt)}; do
    export TREE_ORIGINAL="$here/$file.original"
    cp "$file" "$TREE_ORIGINAL"
    export TREE_SUBJECT="$file"
    kmutate "$file" --root . --run 'bash oracle/mutate.sh' --out "$here/$file.tsv" "$@" || result=1
done
exit "$result"
