#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR/sweep"
for file in "$@"; do
    group=vm
    case "$file" in
        lib) group=work ;;
        refusal|bytes) group=refusal ;;
        selection|rust|manifest|metadata|main|wasm_abi) group=cli ;;
    esac
    kmutate "$file.lsrk" --max "${MAX_FAULTS:-8}" --root . --run "python3 oracle/mutate.py $group" --out "$TMPDIR/sweep/$file.tsv" || test -s "$TMPDIR/sweep/$file.tsv"
done
