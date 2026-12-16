#!/usr/bin/env bash
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export TMPDIR="$LANE_ROOT/scratch"
    export MOTION_RUST="${RUST_TREE:-$LANE_ROOT/rust}"
elif [[ "$#" != 1 || "$1" != build ]]; then
    export MOTION_RUST="${RUST_TREE:-${MOTION_RUST:-$EXACT3_BASE}}"
    mkdir -p "$CARGO_TARGET_DIR"
    export LANE_ROOT="$(mktemp -d "$CARGO_TARGET_DIR/motion.XXXXXXXX")"
    export TMPDIR="$LANE_ROOT/scratch"
    export CARGO_TARGET_DIR="$TMPDIR/target"
    export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$TMPDIR/laser-cache}"
    mkdir -p "$TMPDIR"
fi
set -eu
cd "$(dirname "$0")"
# Keep the archiver and clang together when LLVM is installed off PATH.
if command -v llvm-ar >/dev/null; then
    llvm_bin="$(dirname "$(command -v llvm-ar)")"
    if [[ -x "$llvm_bin/clang" ]]; then export PATH="$llvm_bin:$PATH"; fi
fi
if [[ "$#" == 1 && "$1" == build ]]; then exec python3 -B oracle/library.py; fi
if [[ "$#" == 1 && "$1" == layout ]]; then exec python3 -B oracle/groups.py; fi
exec python3 -B oracle/check.py "$@"
