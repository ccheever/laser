#!/usr/bin/env bash
set -euo pipefail
export TMPDIR="$CARGO_TARGET_DIR/mac-check"
mkdir -p "$TMPDIR"
source oracle/sdk.sh
exec python3 -B oracle/check.py replay
