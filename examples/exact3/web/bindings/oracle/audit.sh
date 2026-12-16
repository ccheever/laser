#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/webbindings/audit"
mkdir -p "$TMPDIR" oracle/audits
export WEB_BINDINGS_TYPES="$PWD/../types.lsrk"
rc=0
for file in *.lsrk; do
    kmutate "$file" --root . --run 'python3 -B oracle/mutant.py' --jobs 1 --max 40 --out "oracle/audits/${file%.lsrk}.tsv" || rc=1
done
exit "$rc"
