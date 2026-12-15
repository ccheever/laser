#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"
export CARGO_PROFILE_TEST_DEBUG=0
export TMPDIR="$CARGO_TARGET_DIR/web-output"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
python3 -B oracle/check.py "${1:-check}"
