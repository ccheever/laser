#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
: "${LASER:?set LASER to the pinned compiler}"
: "${LASER_CACHE_DIR:?set LASER_CACHE_DIR to a writable cache}"
: "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR to a writable build directory}"
if [[ ${1:-} != k ]]; then
    : "${RUST_TREE:?set RUST_TREE to the pinned Exact3 checkout}"
    : "${RUSTUP_TOOLCHAIN:?select the toolchain pinned by the reference}"
fi
export TMPDIR="$CARGO_TARGET_DIR/wm"
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py "$@"
