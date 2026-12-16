#!/bin/sh
set -eu
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
if [ -z "${RUST_TREE:-}" ]; then
    if [ -n "${LANE_ROOT:-}" ]; then RUST_TREE="$LANE_ROOT/rust"
    else RUST_TREE="${EXACT3_BASE:?}"; fi
fi
export RUST_TREE
if [ -n "${CARGO_TARGET_DIR:-}" ]; then
    mkdir -p "$CARGO_TARGET_DIR"
    CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd -P)
    work=$(mktemp -d "$CARGO_TARGET_DIR/vm.XXXXXXXX")
else
    work=$(mktemp -d "${TMPDIR:-$PWD}/vm.XXXXXXXX")
fi
work=$(cd "$work" && pwd -P)
trap 'rm -rf "$work"' EXIT
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$work/target}"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$work/laser-cache}"
export TMPDIR="$work"
python3 -B oracle/check.py "$work" "${1:-check}"
