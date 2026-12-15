#!/usr/bin/env bash
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -euo pipefail
cd "$(dirname "$0")"
if [[ -z "${RUST_TREE:-}" && -n "${LANE_ROOT:-}" ]]; then
    export RUST_TREE="$LANE_ROOT/rust"
fi
if [[ -z "${RUST_TREE:-}" && -n "${EXACT3_BASE:-}" ]]; then
    export RUST_TREE="$EXACT3_BASE"
fi
if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
    CARGO_TARGET_DIR="$(mktemp -d "${TMPDIR:-/tmp}/layout-block.XXXXXXXX")"
    export CARGO_TARGET_DIR
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export TMPDIR="$CARGO_TARGET_DIR/layout-block" CARGO_NET_OFFLINE=true
case "${1:-}" in
    paragraph|corpus) if [[ -z "${RUST_TREE:-}" && -n "${EXACT3_BASE:-}" ]]; then
    export RUST_TREE="$EXACT3_BASE"
fi
if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
    CARGO_TARGET_DIR="$(mktemp -d "${TMPDIR:-/tmp}/layout-block.XXXXXXXX")"
    export CARGO_TARGET_DIR
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export TMPDIR="$TMPDIR-corpus" ;;
    bench) if [[ -z "${RUST_TREE:-}" && -n "${EXACT3_BASE:-}" ]]; then
    export RUST_TREE="$EXACT3_BASE"
fi
if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
    CARGO_TARGET_DIR="$(mktemp -d "${TMPDIR:-/tmp}/layout-block.XXXXXXXX")"
    export CARGO_TARGET_DIR
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export TMPDIR="$TMPDIR-bench" ;;
esac
export PYTHONDONTWRITEBYTECODE=1 PYTHONNOUSERSITE=1
mkdir -p "$TMPDIR/bin"
if command -v llvm-ar >/dev/null; then
    ln -sf "$(command -v llvm-ar)" "$TMPDIR/bin/ar"
fi
export PATH="$TMPDIR/bin:$PATH"
exec python3 -Bu oracle/check.py "$@"
