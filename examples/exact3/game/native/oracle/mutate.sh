#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
out="${CARGO_TARGET_DIR:?}/game-native/mutations"
mkdir -p "$out"
for f in "$@"; do
    kmutate "$f.lsrk" --root . --run "./check.sh replay $f" --max "${FAULTS:-40}" --timeout "${MUTATION_TIMEOUT:-600}" --out "$out/$f.tsv"
done
