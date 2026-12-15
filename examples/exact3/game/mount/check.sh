#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)"
LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd -P)"
if [[ "${1:-all}" != k ]]; then
    RUST_TREE="$(cd "${RUST_TREE:?}" && pwd -P)"
fi
TMPDIR="$(mktemp -d "$CARGO_TARGET_DIR/mount.XXXXXXXX")"
export TMPDIR CARGO_PROFILE_RELEASE_LTO=false
python3 -B oracle/check.py "${1:-all}"
