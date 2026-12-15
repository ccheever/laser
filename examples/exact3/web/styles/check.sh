#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}" "${LASER:?}" "${LASER_LEAN_CHECK:?}"
export CARGO_PROFILE_RELEASE_LTO=false CARGO_NET_OFFLINE=true TMPDIR="$CARGO_TARGET_DIR/webstyles" CARGO_PROFILE_TEST_DEBUG=0 RUST_TEST_THREADS=2
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
python3 -B oracle/check.py "$@"
