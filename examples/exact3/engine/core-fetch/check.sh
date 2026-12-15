#!/bin/bash
set -eu
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-$EXACT3_BASE}"
export PYTHONDONTWRITEBYTECODE=1
export TMPDIR="$CARGO_TARGET_DIR/fetch"
mkdir -p "$TMPDIR"
exec python3 -u oracle/run.py "$@"
