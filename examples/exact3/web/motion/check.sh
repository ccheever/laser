#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
: "${LASER:?set LASER to the pinned compiler}"
if [[ ${1:-} != k ]]; then
    export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE to the pinned Exact3 checkout}}"
    : "${RUSTUP_TOOLCHAIN:?select the toolchain pinned by the reference}"
fi
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    CARGO_TARGET_DIR=$(python3 -B -c 'import tempfile; print(tempfile.mkdtemp(prefix="web-motion-"))')
    export CARGO_TARGET_DIR
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export TMPDIR="$CARGO_TARGET_DIR/wm"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
exec python3 -B oracle/check.py "$@"
