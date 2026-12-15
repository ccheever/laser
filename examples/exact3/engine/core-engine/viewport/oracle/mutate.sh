#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
export CE_HOME="$(cd .. && pwd)" TMPDIR="$CARGO_TARGET_DIR/ce-viewport"
mkdir -p "$TMPDIR"
for name in "$@"; do
    status=0
    kmutate "$name.lsrk" --root . --seed "${SEED:-2}" --max 40 --jobs 1 \
        --run 'python3 -B oracle/mutate.py '"$name" \
        --out "$TMPDIR/$name.tsv" || status=$?
    if (( status>1 )); then exit "$status"; fi
done
