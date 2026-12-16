#!/bin/sh
set -eu
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?}/rust}"
mkdir -p "$CARGO_TARGET_DIR"
work=$(mktemp -d "$CARGO_TARGET_DIR/vm.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
export TMPDIR="$work"
exec_arg=${1:-check}
python3 -B oracle/check.py "$work" "$exec_arg"
