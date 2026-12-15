#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_LTO=false
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd)"
export TMPDIR="$CARGO_TARGET_DIR"
python3 -B ../../base/refresh.py vendor/base/006 >&2
if [[ ${1:-} == k ]]; then
    exec python3 -B oracle/standalone.py
fi
: "${RUST_TREE:?}"
exec python3 -B oracle/check.py "$@"
