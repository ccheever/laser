#!/bin/bash
set -eu
cd "$(dirname "$0")/.."
source oracle/environment.sh
export SCHEMA_ORIGINAL="$PWD" SCHEMA_CACHE="$TMPDIR/schema-mutations"
mkdir -p "$SCHEMA_CACHE"
: > "$SCHEMA_CACHE/outcomes"
if [ "$#" -eq 0 ]; then set -- *.lsrk; fi
for SCHEMA_FILE in "$@"; do
    export SCHEMA_FILE
    echo "$SCHEMA_FILE"
    kmutate "$SCHEMA_FILE" --root . --seed 1 --max 1 --out "$SCHEMA_CACHE/$SCHEMA_FILE.tsv" \
        --run 'if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; exec python3 -B oracle/fault.py'
done
