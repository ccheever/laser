#!/bin/bash
set -eu
cd "$(dirname "$0")"
case "${1:-}" in
    build|probe|replay|scan) unset RUST_TREE ;;
    *) export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE or EXACT3_BASE}}" ;;
esac
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(mktemp -d)}"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}" CARGO_TERM_COLOR=never
export PYTHONOPTIMIZE=0
exec python3 -u -B oracle/run.py "$@"
