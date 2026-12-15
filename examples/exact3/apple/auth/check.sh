#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}" "${K_PIN:?}"
case "$*" in
    k) unset RUST_TREE ;;
    ""|bench) : "${RUST_TREE:?Set RUST_TREE to the pinned Exact3 checkout}" "${EXACT3_PIN:?}" ;;
    *) echo 'usage: ./check.sh [k|bench]' >&2; exit 2 ;;
esac
export TMPDIR="$CARGO_TARGET_DIR/apple_auth/tmp" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR"
exec python3 -u oracle/run.py "$@"
