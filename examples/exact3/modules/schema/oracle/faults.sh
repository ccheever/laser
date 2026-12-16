#!/bin/bash
set -eu
cd "$(dirname "$0")/.."
source oracle/environment.sh
export SCHEMA_ORIGINAL="$PWD" SCHEMA_CACHE="$TMPDIR/schema-mutations"
mkdir -p "$SCHEMA_CACHE/shared"
: > "$SCHEMA_CACHE/outcomes"
if [ "$#" -eq 0 ]; then set -- *.lsrk shared/*.lsrk; fi
for SCHEMA_FILE in "$@"; do
    export SCHEMA_FILE
    echo "$SCHEMA_FILE"
    trial=oracle/fault.py
    case "$SCHEMA_FILE" in
        shared/provider.lsrk|shared/local_build.lsrk) trial="oracle/providers.py fault" ;;
    esac
    kmutate "$SCHEMA_FILE" --root . --seed 1 --max 1 --out "$SCHEMA_CACHE/$SCHEMA_FILE.tsv" \
        --run "exec python3 -B $trial"
done
