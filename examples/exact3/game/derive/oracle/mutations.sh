#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $# == 0 ]]; then set -- codec evolve data list assets attributes development types calls dispatch bindings kinds shared/gdr_construct shared/gdr_core; fi
for file in "$@"; do
    mode=sweep
    case "$file" in
        shared/gdr_construct) mode=shared-sweep ;;
        shared/gdr_core) mode="shared-sweep core" ;;
        types|calls|dispatch|bindings|kinds) mode=own ;;
        list|assets|attributes|development) mode="sweep small" ;;
    esac
    kmutate "$file.lsrk" --root . --run "./check.sh $mode" --jobs 2 --out "$TMPDIR/${file##*/}.tsv"
done
