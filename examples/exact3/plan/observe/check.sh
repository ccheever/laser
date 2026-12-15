#!/bin/sh
set -eu
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export CARGO_PROFILE_RELEASE_LTO=false
export PYTHONDONTWRITEBYTECODE=1 PYTHONOPTIMIZE=0
python3 oracle/check.py "$@"
