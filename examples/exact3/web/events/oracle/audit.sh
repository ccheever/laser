#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/web_events" EVENT_ROOT="$PWD"
export EVENT_TESTS="$TMPDIR/mutations.tests"
mkdir -p "$TMPDIR/k" oracle/kmutate
./check.sh prepare
cp ./*.lsrk "$TMPDIR/k/"
if [[ $# == 0 ]]; then set -- *.lsrk; fi
for file in "$@"; do
    export EVENT_FILE="$file"
    kmutate "$TMPDIR/k/$file" --root "$TMPDIR/k" --run 'python3 -B "$EVENT_ROOT/oracle/mutate.py"' --out "oracle/kmutate/$file.tsv" || echo "review $file"
done
