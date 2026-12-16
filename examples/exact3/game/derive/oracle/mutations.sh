#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $# == 0 ]]; then set -- codec evolve data list assets attributes development types; fi
for file in "$@"; do
    mode=sweep
    case "$file" in
        list|assets|attributes|development|types) mode="sweep small" ;;
    esac
    kmutate "$file.lsrk" --root . --run "./check.sh $mode" --jobs 2 --out "$TMPDIR/$file.tsv"
done
