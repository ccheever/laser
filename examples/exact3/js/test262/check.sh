#!/bin/sh
set -eu
cd "$(dirname "$0")"
export TMPDIR="$CARGO_TARGET_DIR/t262-tmp"
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py "$@"
