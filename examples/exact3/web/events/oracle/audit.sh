#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/web_events" EVENT_ROOT="$PWD"
mkdir -p "$TMPDIR" oracle/kmutate
stage="$(mktemp -d "$TMPDIR/audit.XXXXXXXX")"
export EVENT_TESTS="$stage/tests"
./check.sh prepare
mkdir "$stage/k"
cp ./*.lsrk "$stage/k/"
if [[ $# == 0 ]]; then set -- *.lsrk; fi
for file in "$@"; do
    export EVENT_FILE="$file"
    kmutate "$stage/k/$file" --root "$stage/k" --run 'python3 -B "$EVENT_ROOT/oracle/mutate.py"' --out "$stage/$file.tsv" || echo "review $file"
    test -s "$stage/$file.tsv"
    cp "$stage/$file.tsv" "oracle/kmutate/$file.tsv"
done
