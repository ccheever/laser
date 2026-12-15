#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export PYTHONDONTWRITEBYTECODE=1
export CARGO_PROFILE_RELEASE_LTO=false
exec python3 oracle/check.py "$@"
