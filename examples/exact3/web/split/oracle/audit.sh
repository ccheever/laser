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
    kmutate "$file.lsrk" --root . --jobs 1 --max "${MUTATIONS:-8}" --seed 7 \
        --run './check.sh replay' --out "$TMPDIR/$file.tsv" || rc=1
done
exit "$rc"
