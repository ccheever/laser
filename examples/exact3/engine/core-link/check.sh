#!/bin/sh
set -eu
cd "$(dirname "$0")"
export TMPDIR="$CARGO_TARGET_DIR/cl_work"
if [ "${1:-}" = bench ]; then TMPDIR="${TMPDIR}_bench"; fi
mkdir -p "$TMPDIR"
exec python3 -Bu oracle/check.py "$@"
