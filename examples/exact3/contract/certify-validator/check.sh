#!/usr/bin/env bash
set -eu
: "${RUST_TREE:?point RUST_TREE at the reference checkout}"
: "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR}" "${LASER_CACHE_DIR:?set LASER_CACHE_DIR}"
: "${LASER:?set LASER}" "${LASER_LEAN_CHECK:?set LASER_LEAN_CHECK}"
export RUST_TREE="$(realpath "$RUST_TREE")"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(realpath "$CARGO_TARGET_DIR")"
export LASER_CACHE_DIR="$(realpath "$LASER_CACHE_DIR")"
export TMPDIR="$CARGO_TARGET_DIR/exact3-oracles/tmp"
mkdir -p "$TMPDIR"
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1
cd "$(dirname "$0")"
exec python3 oracle/check.py "$@"
