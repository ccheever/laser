#!/bin/sh
set -eu
cd "$(dirname "$0")"
: "${CARGO_TARGET_DIR:?}" "${LASER:?}" "${LASER_CACHE_DIR:?}" "${LASER_LEAN_CHECK:?}"
mkdir -p "$CARGO_TARGET_DIR/xtc/tmp"
export CARGO_NET_OFFLINE=true
# Suppress debug symbols in large test binaries. Keep debug assertions on.
export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-0}"
export CARGO_PROFILE_TEST_DEBUG="${CARGO_PROFILE_TEST_DEBUG:-0}"
# Session sockets need a short path on Darwin. Keep the caller's scratch
# temp directory if supplied, before nesting the compiler work directory.
export XTC_SESSION_TMP="${XTC_SESSION_TMP:-${TMPDIR:-$CARGO_TARGET_DIR/xtc/tmp}}"
export TMPDIR="$CARGO_TARGET_DIR/xtc/tmp" PYTHONDONTWRITEBYTECODE=1
export XTC_SDK="${SDKROOT:-}"
case "${1:-full}" in
  full|joined) exec python3 -B oracle/combined.py "$@" ;;
esac
exec python3 -B oracle/check.py "$@"
