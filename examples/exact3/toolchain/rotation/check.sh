#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
: "${CARGO_TARGET_DIR:?}" "${RUST_TREE:?}" "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}"
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1
export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-0}"
export CARGO_PROFILE_TEST_DEBUG="${CARGO_PROFILE_TEST_DEBUG:-0}"
export XTC_SDK="${XTC_SDK-${SDKROOT:-}}"
mkdir -p "$CARGO_TARGET_DIR/xtc/rotation/xtc/tmp"
export TMPDIR="$CARGO_TARGET_DIR/xtc/rotation/xtc/tmp"
exec python3 -B rotation/oracle/check.py "$@"
