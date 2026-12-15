#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/android_hybrid"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_TEST_DEBUG=0
if [[ -z "${RUST_TREE:-}" && -n "${LANE_ROOT:-}" ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
exec python3 navigation/oracle/nav.py "$@"
