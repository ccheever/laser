#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${K_PIN:?}" "${EXACT3_PIN:?}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?}}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(mktemp -d)}"
mkdir -p "$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export TMPDIR="$CARGO_TARGET_DIR/filesystem-work" PYTHONDONTWRITEBYTECODE=1
export FS_BUILD_DIR="$TMPDIR"
# contract's gallery test constructs a path outside any target or
# node_modules component. Keep its temporary data apart from Cargo.
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR/filesystem-fixtures"
export FS_FIXTURES="$(cd "$LASER_CACHE_DIR/filesystem-fixtures" && pwd -P)"
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false
unset FS_CHALLENGE FS_TRACE FS_WITNESS SKIP_BODY SKIP_MODE
if [ "$#" = 1 ] && [ "$1" = bench ]; then
    bash oracle/reference.sh
    bash oracle/build.sh
    python3 oracle/bench.py
elif [ "$#" = 1 ] && [ "$1" = nt ]; then
    python3 -u oracle/check.py nt
else
    test "$#" = 0
    python3 -u oracle/check.py
fi
