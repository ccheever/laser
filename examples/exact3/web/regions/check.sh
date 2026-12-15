#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false
export BUN_CONFIG_NO_INSTALL=1 CARGO_NET_OFFLINE=true
export TMPDIR="$CARGO_TARGET_DIR/regions-tmp"
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py "$@"
