#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
source ../oracle/env.sh
export CARGO_PROFILE_DEV_DEBUG=0 RUST_TEST_THREADS=2 LEAN_NUM_THREADS=2
export TMPDIR="$CARGO_TARGET_DIR/ce-origin"
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py "$@"
