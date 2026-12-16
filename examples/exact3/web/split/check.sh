#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)"
export TMPDIR="$CARGO_TARGET_DIR/websplit"
case "${1:-check}" in
    replay|fast|k) ;;
    *) : "${RUST_TREE:?set RUST_TREE to the pinned Rust checkout}" ;;
esac
export CARGO_NET_OFFLINE=true CARGO_PROFILE_TEST_DEBUG=0
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
exec python3 -B oracle/check.py "$@"
