#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export CARGO_PROFILE_RELEASE_LTO=false
case "${1:-}" in
    build|fault|mutate) ;;
    *) : "${RUST_TREE:?Set RUST_TREE to the pinned Rust checkout}" ;;
esac
export TMPDIR="$CARGO_TARGET_DIR/inventory/tmp"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
python3 -B oracle/check.py "$@"
