#!/usr/bin/env bash
set -euo pipefail
export CARGO_PROFILE_RELEASE_LTO=false
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
