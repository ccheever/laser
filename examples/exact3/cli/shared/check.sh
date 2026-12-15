#!/bin/sh
set -eu
export TMPDIR="$CARGO_TARGET_DIR/xcli/tmp"
mkdir -p "$TMPDIR"
exec python3 -B "$(dirname "$0")/check.py"
