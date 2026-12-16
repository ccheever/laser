#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/webbindings/audit"
mkdir -p "$TMPDIR" oracle/audits
export WEB_BINDINGS_TYPES="$PWD/../types.lsrk"
# Only this implementation changed since the retained per-file audits.
kmutate constants.lsrk --root . --fast 'python3 -B oracle/mutant.py --fast' \
  --run 'python3 -B oracle/mutant.py' --jobs 1 --max 40 --timeout 120 --out "$TMPDIR/constants.tsv"
