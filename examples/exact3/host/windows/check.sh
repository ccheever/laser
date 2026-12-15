#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/windows-check"
mkdir -p "$TMPDIR"
export PYTHONDONTWRITEBYTECODE=1
export CARGO_PROFILE_RELEASE_LTO=false
if [[ ${1:-} != k-only ]]; then : "${RUST_TREE:?}"; fi
exec python3 oracle/check.py "$@"
