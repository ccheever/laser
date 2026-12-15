#!/usr/bin/env bash
set -eu
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${K_PIN:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd -P)"
export TMPDIR="$CARGO_TARGET_DIR" PYTHONDONTWRITEBYTECODE=1
# The Rust harness links the Cargo artifacts with rustc -Clto=thin.
export CARGO_PROFILE_RELEASE_LTO=thin
ulimit -c 0
case "${1:-}" in
    build|owner) ;;
    *) : "${RUST_TREE:?}" "${EXACT3_PIN:?}"
       export RUST_TREE="$(cd "$RUST_TREE" && pwd -P)" ;;
esac
cd "$(dirname "$0")"
case "${1:-}" in
    build|owner) exec python3 oracle/check.py "$@" ;;
    ""|stress|bench|audit) exec python3 oracle/stock/run.py "$@" ;;
    *) echo "usage: ./check.sh [build|owner|stress|bench|audit]" >&2; exit 2 ;;
esac
