#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd)
if [[ ${1:-} != k-only ]]; then
    RUST_TREE=$(cd "${RUST_TREE:?set RUST_TREE to the Exact3 checkout}" && pwd)
    export RUST_TREE
fi
export S="$CARGO_TARGET_DIR/vulkan_walk"
mkdir -p "$S"
export TMPDIR="$S" PYTHONDONTWRITEBYTECODE=1
unset PYTHONOPTIMIZE
cd "$(dirname "$0")"
exec python3 oracle/walk.py "$@"
