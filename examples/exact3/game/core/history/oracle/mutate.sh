#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export HISTORY_CORE="$(cd .. && pwd -P)"
export TMPDIR="$CARGO_TARGET_DIR"
for f in "$@"; do
    kmutate "$f" --root . --max "${MUTATION_COUNT:-8}" --seed 1 --out "$CARGO_TARGET_DIR/$f.tsv" --run './check.sh replay'
done
