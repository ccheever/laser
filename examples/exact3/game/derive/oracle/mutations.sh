#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
for file in "${@:-}"; do
    mode=sweep
    case "$file" in
        list|assets|attributes|development|types) mode="sweep small" ;;
    esac
    kmutate "$file.lsrk" --root . --run "./check.sh $mode" --jobs 2 --out "$TMPDIR/$file.tsv"
done
