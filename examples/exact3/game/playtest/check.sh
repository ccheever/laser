#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?Exact3 source root}}"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(mktemp -d "${TMPDIR:-/tmp}/playtest-build.XXXXXXXX")}"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
mkdir -p "$LASER_CACHE_DIR"
mkdir -p "$CARGO_TARGET_DIR"
export TMPDIR="$CARGO_TARGET_DIR"
export WORK="$(mktemp -d "$TMPDIR/playtest.XXXXXXXX")"
export RUST_TEST_THREADS=2
if [[ ${1:-} == audit ]]; then
    exec python3 -B oracle/audit.py
fi
exec python3 -B oracle/check.py "$@"
