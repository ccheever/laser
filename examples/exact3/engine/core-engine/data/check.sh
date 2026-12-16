#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
source ../oracle/env.sh
export TMPDIR="$CARGO_TARGET_DIR/ce-data"
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py "$@"
