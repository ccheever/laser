#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
: "${LASER:?set LASER}" "${LASER_LEAN_CHECK:?set LASER_LEAN_CHECK}"
if [ -z "${CARGO_TARGET_DIR:-}" ]; then
    CARGO_TARGET_DIR=$(mktemp -d)
fi
export CARGO_TARGET_DIR LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd -P)"
# Apple ld cannot consume the LLVM bitcode embedded in thin-LTO rlibs.
export CARGO_PROFILE_RELEASE_LTO=false
if [ "${1:-}" != k ]; then
    export RUST_TREE="${RUST_TREE:-../../../../rust}"
fi
export TMPDIR="$CARGO_TARGET_DIR/exact-fs-oracle"
mkdir -p "$TMPDIR"
if [ "${1:-}" = bench ]; then
    # Start from the shell so the Python runner does not set the RSS high water mark.
    python3 -B oracle/run.py bench
    exec "$TMPDIR/bench"
fi
exec python3 -B oracle/run.py "$@"
