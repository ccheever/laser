#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export WEB_PARENT="$(cd .. && pwd)"
export TMPDIR="$CARGO_TARGET_DIR/split-audit"
mkdir -p "$TMPDIR"
export CARGO_TARGET_DIR="$TMPDIR"
for file in "$@"; do
    kmutate "$file.lsrk" --root . --jobs 1 --max "${MUTATIONS:-3}" --seed 1 \
        --run './check.sh replay' --out "$TMPDIR/$file.tsv" || {
            test -f "$TMPDIR/$file.tsv" || exit 1
        }
done
