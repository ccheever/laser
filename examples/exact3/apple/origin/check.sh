#!/usr/bin/env bash
set -eu
export CARGO_PROFILE_RELEASE_LTO=false
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/apple_origin"
if [ "${1:-}" = bench ]; then export TMPDIR="${TMPDIR}_bench"; fi
case "${1:-}" in
  integrated|matrix) export CARGO_PROFILE_TEST_DEBUG=0 ;;
esac
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
exec python3 -B oracle/check.py "$@"
