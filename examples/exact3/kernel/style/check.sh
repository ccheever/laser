#!/bin/bash
set -e
if [[ -n ${LANE_ROOT:-} && -z ${RUST_TREE:-} ]]; then
    # Preserve explicit build isolation when the launcher is already sourced.
    if [[ -z ${LASER:-} || -z ${CARGO_TARGET_DIR:-} ]]; then
        source "$LANE_ROOT/lane-env.sh"
    fi
    export RUST_TREE="$LANE_ROOT/rust"
fi
set -uo pipefail
: "${RUST_TREE:=${EXACT3_BASE:-}}"
export RUST_TREE
: "${CARGO_TARGET_DIR:=${TMPDIR:-/tmp}/exact-style-$UID}"
: "${LASER_CACHE_DIR:=$CARGO_TARGET_DIR/laser-cache}"
export CARGO_TARGET_DIR LASER_CACHE_DIR
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
if [[ -z "$RUST_TREE" ]]; then unset RUST_TREE; fi
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/ks-tmp"
mkdir -p "$TMPDIR/bin"
if command -v llvm-ar >/dev/null; then
    archive_tool=$(command -v llvm-ar)
    ln -sf "$archive_tool" "$TMPDIR/bin/ar"
    export PATH="$TMPDIR/bin:$(dirname "$archive_tool"):$PATH"
fi
exec python3 -B oracle/check.py "$@"
