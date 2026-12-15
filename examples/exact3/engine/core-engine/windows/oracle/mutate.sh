#!/usr/bin/env bash
set -uo pipefail
cd "$(dirname "$0")/.."
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    CARGO_TARGET_DIR=$(mktemp -d)
    export CARGO_TARGET_DIR
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export RUST_TREE="${RUST_TREE:-.}"
export TMPDIR="${CE_WINDOWS_TMP:-$CARGO_TARGET_DIR/ce-windows}"
mkdir -p "$TMPDIR"
for file in "$@"; do
    kmutate "$file.lsrk" --root . --seed 1212 --max 40 --jobs 2 --out "$TMPDIR/$file.tsv" \
        --run "if [ -n \"\$BASH_ENV\" ]; then . \"\$BASH_ENV\"; fi; python3 -B oracle/mutation.py $file"
done
