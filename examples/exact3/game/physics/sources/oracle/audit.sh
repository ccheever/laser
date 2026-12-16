#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
mkdir -p "$CARGO_TARGET_DIR/ps_audit"
python3 -B oracle/contract.py
for file in *.lsrk; do
    if grep -q 'fn ps_' "$file"; then
        kmutate "$file" --root . --run './check.sh replay' --out "$CARGO_TARGET_DIR/ps_audit/$file.tsv"
    fi
done
