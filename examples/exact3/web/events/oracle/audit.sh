#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/web_events" EVENT_ROOT="$PWD"
mkdir -p "$TMPDIR" oracle/kmutate
stage="$(mktemp -d "$TMPDIR/audit.XXXXXXXX")"
trap 'rm -rf "$stage"' EXIT
export EVENT_TESTS="$stage/tests"
./check.sh prepare
mkdir "$stage/k"
cp ./*.lsrk "$stage/k/"
if [[ $# == 0 ]]; then set -- *.lsrk; fi
for file in "$@"; do
    export EVENT_FILE="$file"
    # Replay only this file's affected vectors. If the Wasm stage accepts,
    # run the same projection on native, sanitized native and Pilot too.
    code=0
    kmutate "$stage/k/$file" --root "$stage/k" --jobs 2 --max 40 \
        --fast 'python3 -B "$EVENT_ROOT/oracle/mutate.py"' \
        --run 'python3 -B "$EVENT_ROOT/oracle/mutate.py" --native' \
        --out "$stage/$file.tsv" || code=$?
    if (( code > 1 )); then exit "$code"; fi
    test -s "$stage/$file.tsv"
    cp "$stage/$file.tsv" "oracle/kmutate/$file.tsv"
done
