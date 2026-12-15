#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
    CARGO_TARGET_DIR=$(mktemp -d)
fi
mkdir -p "$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
export TMPDIR="$CARGO_TARGET_DIR/terminal-check"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$TMPDIR/cache}"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
if [[ -z "${RUST_TREE:-}" && -n "${LANE_ROOT:-}" && -d "$LANE_ROOT/rust" ]]; then
    export RUST_TREE="$LANE_ROOT/rust"
fi
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
source oracle/linker.sh
exec python3 -B oracle/check.py "$@"
