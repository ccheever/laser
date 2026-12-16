#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
cd "$(dirname "$0")"
if [[ "${1:-}" == jvm ]]; then
    export CARGO_TARGET_DIR="$CARGO_TARGET_DIR/jvm"
fi
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd -P)/android_hybrid"
export TMPDIR="$CARGO_TARGET_DIR/android_hybrid"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_TEST_DEBUG=0
if [[ -z "${RUST_TREE:-}" && -n "${LANE_ROOT:-}" ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
case "${1:-check}" in
    check|audit|incremental) exec python3 oracle/combined.py "$@" ;;
    *) exec python3 oracle/check.py "$@" ;;
esac
