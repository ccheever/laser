#!/usr/bin/env bash
set -eu
unset PYTHONOPTIMIZE
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export CARGO_PROFILE_RELEASE_LTO=false
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
