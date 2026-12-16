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
    attempts=3
    case "$SCHEMA_FILE" in
        # Seed 1 changes the exclusive range token to invalid K once
        # in each of these files. Keep the rejection and add a trial.
        projection.lsrk|shared/module_schema.lsrk) attempts=4 ;;
        shared/provider.lsrk|shared/local_build.lsrk) trial="oracle/providers.py fault"; attempts=1 ;;
    esac
    kmutate "$SCHEMA_FILE" --root . --seed 1 --max "$attempts" --timeout 3600 --out "$SCHEMA_CACHE/$SCHEMA_FILE.tsv" \
        --run "exec python3 -B $trial" || {
        python3 -B oracle/equivalence.py "$SCHEMA_CACHE/$SCHEMA_FILE.tsv" "$attempts"
    }
done
