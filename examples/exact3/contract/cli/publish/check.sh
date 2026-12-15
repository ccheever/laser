#!/usr/bin/env bash
set -eu
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${RUST_TREE:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
exec python3 -u oracle/check.py "$@"
