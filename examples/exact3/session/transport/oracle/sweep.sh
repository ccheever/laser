#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"/..
source ./environment.sh
export SES_SHARED="$(cd ../shared && pwd)"
export SES_TYPES="$(cd .. && pwd)/types.lsrk"
export TMPDIR="$CARGO_TARGET_DIR/transport_sweep"
mkdir -p "$TMPDIR"
python3 -B oracle/sweeps.py begin
result=0
for file in "$@"; do
    export SES_FILE="$file"
    kmutate "$file.lsrk" --root . --fast 'python3 -B oracle/portable.py fast' \
        --run 'python3 -B oracle/portable.py full' --jobs 2 --max 40 \
        --out "$CARGO_TARGET_DIR/$file.tsv" || result=$?
done
python3 -B oracle/sweeps.py finish "$@"
exit "$result"
