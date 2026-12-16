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
if [[ $# == 0 ]]; then echo "Pass changed files" >&2; exit 2; fi
jobs=${REGIONS_MUTATION_JOBS:-1}
[[ "$jobs" == 1 || "$jobs" == 2 ]]
setup='if [ -n "$REGIONS_REPLAY_ENV" ]; then . "$REGIONS_REPLAY_ENV"; fi;'
for src in "$@"; do
    echo "$src"
    export REGIONS_SWEEP_FILE="$src"
    kmutate "$src" --root . --max 12 --seed 41 --jobs "$jobs" \
        --out "$TMPDIR/$src.tsv" --fast "$setup ./check.sh fast" --run "$setup ./check.sh replay" || code=1
done
exit "$code"
