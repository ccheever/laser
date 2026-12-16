#!/usr/bin/env bash
set -eu
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export CARGO_PROFILE_RELEASE_LTO=false
mkdir -p "$CARGO_TARGET_DIR"
export TMPDIR="$(cd "$CARGO_TARGET_DIR" && pwd)" PYTHONDONTWRITEBYTECODE=1
cd "$(dirname "$0")"
exec python3 oracle/check.py "$@"
