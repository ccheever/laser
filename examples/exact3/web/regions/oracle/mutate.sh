#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
export REGIONS_PEERS="$PWD/.."
export WEB_TYPES="$PWD/../types.lsrk"
mkdir -p "$CARGO_TARGET_DIR"
TMPDIR=$(mktemp -d "$CARGO_TARGET_DIR/mutations.XXXXXXXX")
export TMPDIR
echo "Mutation reports $TMPDIR"
code=0
if [[ $# == 0 ]]; then set -- *.lsrk; fi
for src in "$@"; do
    echo "$src"
    kmutate "$src" --root . --max 12 --seed 41 --jobs "${REGIONS_MUTATION_JOBS:-1}" \
        --out "$TMPDIR/$src.tsv" --run 'if [ -n "$REGIONS_REPLAY_ENV" ]; then . "$REGIONS_REPLAY_ENV"; fi; ./check.sh replay' || code=1
done
exit "$code"
