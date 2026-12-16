#!/usr/bin/env bash
set -eo pipefail
set -u
cd "$(dirname "$0")/.."
if [[ $# == 0 ]]; then set -- $(cat SOURCES CONSUMERS); fi
export LA_API=$(cd .. && pwd)
export TMPDIR="$CARGO_TARGET_DIR/layout-jobs"
mkdir -p "$TMPDIR"
for file in "$@"; do
    export LA_FAULT="$file"
    result="$TMPDIR/$file.tsv"
    rm -f "$result"
    kmutate "$file" --root . --max 40 --jobs 2 --fast './check.sh fast' --run './check.sh test' --out "$result" || [[ -s "$result" ]]
    # The named deterministic provider has only thirty possible edits.
    expected=40
    if [[ "$file" == deterministic.lsrk ]]; then expected=30; fi
    [[ $(wc -l < "$result") -eq $((expected + 1)) ]]
done
python3 -B oracle/audit.py "$@"
