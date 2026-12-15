#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/ce-routes"
mkdir -p "$TMPDIR"
for name in "$@"; do
    cmd="python3 -B oracle/mutate.py $name"
    if [ "$name" = covered ]; then cmd='./check.sh mutant'; fi
    kmutate "$name.lsrk" --root . --run "$cmd" --out "oracle/$name.tsv"
done
