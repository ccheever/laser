#!/bin/bash
set -uo pipefail
fail=0
export AR_BASE="$1"
export TMPDIR="$CARGO_TARGET_DIR"
for f in $(cat join); do
    echo "$f"
    export FILE="$f"
    kmutate "$f" --root . --run 'bash oracle/mutant.sh "$AR_BASE"' --max "${MUTATIONS:-2}" --out "$2/$f.tsv" || fail=1
done
exit "$fail"
