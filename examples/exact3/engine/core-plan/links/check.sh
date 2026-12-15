#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    CARGO_TARGET_DIR=$(mktemp -d)
    export CARGO_TARGET_DIR
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
case "${1:-}" in
    build|replay) ;;
    *) export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?supply the pinned Rust checkout}}" ;;
esac
exec python3 -B oracle/check.py "$@"
