#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $# == 0 ]]; then set -- codec evolve data list assets attributes development types calls dispatch bindings kinds shared/gdr_construct shared/gdr_core; fi
status=0
for file in "$@"; do
    mode="sweep small"
    case "$file" in
        shared/*) mode="shared-sweep all" ;;
        codec|evolve|data) mode=sweep ;;
    esac
    echo "$file" >&2
    kmutate "$file.lsrk" --root . --fast "./check.sh fast $file" --run "./check.sh $mode" \
        --max 40 --jobs 2 --out "$TMPDIR/${file##*/}.tsv" || status=$?
done
exit "$status"
