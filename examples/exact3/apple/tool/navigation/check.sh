#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export CARGO_PROFILE_TEST_DEBUG=0
export CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="${CARGO_TARGET_DIR:?}/navigation"
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py "$@"
