#!/bin/bash
set -eu
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export PYTHONOPTIMIZE=0
exec python3 -B oracle/run.py "$@"
