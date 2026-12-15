#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export CARGO_NET_OFFLINE=true PYTHONNOUSERSITE=1
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    export CARGO_TARGET_DIR="$(mktemp -d)"
    echo "Build directory is $CARGO_TARGET_DIR"
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
case ${1:-check} in
    source|build|vectors) ;;
    *) export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?Set RUST_TREE to the pinned Rust checkout}}" ;;
esac
export TMPDIR="$CARGO_TARGET_DIR/layout-lists"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
ulimit -c 0
exec python3 -Bu oracle/gate.py "$@"
