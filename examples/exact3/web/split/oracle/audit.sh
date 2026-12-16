#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export WEB_PARENT="$(cd .. && pwd)"
export TMPDIR="$CARGO_TARGET_DIR/split-audit"
mkdir -p "$TMPDIR"
export CARGO_TARGET_DIR="$TMPDIR"
rc=0
for file in "$@"; do
    rm -f "$TMPDIR/$file.tsv"
    # The TSV reports the operator but not its column. Record every
    # passing copy, including the original, so the collector can tell
    # two comparisons on the same line apart.
    export SPLIT_SOURCE="$file.lsrk" SPLIT_PASSES="$TMPDIR/$file.passed"
    : > "$SPLIT_PASSES"
    kmutate "$file.lsrk" --root . --jobs 1 --max "${MUTATIONS:-8}" --seed 7 \
        --run './check.sh replay && shasum -a 256 "$SPLIT_SOURCE" >> "$SPLIT_PASSES"' --out "$TMPDIR/$file.tsv" || {
        code=$?
        if [[ "$code" != 1 ]] || ! python3 -B oracle/sweep.py "$file"; then rc=1; fi
    }
done
exit "$rc"
