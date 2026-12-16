#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
export CE_HOME="$(cd .. && pwd)" TMPDIR="$CARGO_TARGET_DIR/ce-input"
mkdir -p "$TMPDIR" oracle/sweeps
for file in "$@"; do
    export CE_SOURCE="$file"
    pin=$("$LASER" --version)
    kmutate "$file" --timeout 180 --root . --run './check.sh mutate' --out "oracle/sweeps/${file%.lsrk}.tsv"
    printf '%s\n' "$pin" > "oracle/sweeps/${file%.lsrk}.pin"
done
