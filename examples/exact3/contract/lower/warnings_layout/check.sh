#!/usr/bin/env bash
set -eu
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export PYTHONDONTWRITEBYTECODE=1
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
