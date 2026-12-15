#!/usr/bin/env bash
set -eu
: "$LASER" "$LASER_LEAN_CHECK" "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_PROFILE_RELEASE_LTO=false
export SCENE_DIR="$(cd "$(dirname "$0")" && pwd -P)" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd -P)/scene-v2"
if [ "$#" = 0 ] || [ "$1" != build ]; then
    export RUST_TREE="$(cd "$RUST_TREE" && pwd -P)"
fi
export TMPDIR="$CARGO_TARGET_DIR/scene-check"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
cd "$TMPDIR"
exec python3 "$SCENE_DIR/oracle/check.py" "$@"
