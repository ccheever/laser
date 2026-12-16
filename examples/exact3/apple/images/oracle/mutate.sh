#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
export TMPDIR="${CARGO_TARGET_DIR:?}/aim" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR"
exec python3 oracle/mutation_inputs.py sweep "$@"
