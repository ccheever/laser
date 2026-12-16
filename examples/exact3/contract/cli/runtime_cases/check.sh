#!/bin/sh
set -eu
cd "$(dirname "$0")"
: "${CARGO_TARGET_DIR:?}" "${LASER:?}" "${LASER_CACHE_DIR:?}" "${LASER_LEAN_CHECK:?}"
case "${1:-check}" in
    build|local|bench|audit|trial|fast|replay) ;;
    *) if [ -z "${RUST_TREE:-}" ] && [ -n "${LANE_ROOT:-}" ]; then export RUST_TREE="$LANE_ROOT/rust"; fi
       : "${RUST_TREE:?point RUST_TREE at the pinned Exact3 checkout}" ;;
esac
export TMPDIR="$CARGO_TARGET_DIR/runtime-tmp" CARGO_PROFILE_TEST_DEBUG=0
export CARGO_PROFILE_RELEASE_LTO=false PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py "$@"
