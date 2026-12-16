#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"/..
source ./environment.sh
export SES_SHARED="$(cd ../shared && pwd)"
export SES_TYPES="$(cd .. && pwd)/types.lsrk"
export TMPDIR="$CARGO_TARGET_DIR/tmp"
mkdir -p "$TMPDIR"
result=0
for file in "$@"; do
    export SES_REPLAY_DEST="transport_mutation_$file"
    kmutate "$file.lsrk" --root . --run 'python3 -B oracle/run.py replay' --jobs 1 --out "$CARGO_TARGET_DIR/$file.tsv" || result=$?
done
exit "$result"
