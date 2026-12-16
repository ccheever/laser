#!/usr/bin/env bash
set -euo pipefail
# The calling shell supplies the pinned tools and scratch directories.
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_PROFILE_RELEASE_LTO=false TMPDIR="$CARGO_TARGET_DIR"
cd "$(dirname "$0")"
exec python3 -B oracle/check.py "$@"
