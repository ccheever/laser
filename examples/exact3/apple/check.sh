#!/usr/bin/env bash
set -eu
if [ "${1:-}" = build ]; then
    if [ -z "${CARGO_TARGET_DIR:-}" ]; then
        CARGO_TARGET_DIR=$(mktemp -d "${TMPDIR:-/tmp}/apple-build.XXXXXXXX")
        printf 'Build directory %s\n' "$CARGO_TARGET_DIR"
    fi
    export CARGO_TARGET_DIR LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
    mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
    CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
    LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd)
fi
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}"
export TMPDIR="$CARGO_TARGET_DIR/apple-check"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
exec python3 oracle/combined.py "$@"
