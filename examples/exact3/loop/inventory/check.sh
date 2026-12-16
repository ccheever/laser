#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
if [[ -z ${CARGO_TARGET_DIR:-} || -z ${LASER_CACHE_DIR:-} ]]; then
    scratch=$(mktemp -d)
    trap 'rm -rf -- "$scratch"' EXIT
    export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$scratch/target}"
    export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$scratch/cache}"
fi
case "${1:-}" in
    build|fault|mutate) ;;
    *) export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
       : "${RUST_TREE:?Set RUST_TREE to the pinned Rust checkout}" ;;
esac
export TMPDIR="$CARGO_TARGET_DIR/inventory/tmp"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_RELEASE_LTO=false
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
python3 -B oracle/check.py "$@"
