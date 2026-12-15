#!/usr/bin/env bash
set -eu
unset PYTHONOPTIMIZE
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export CARGO_PROFILE_RELEASE_LTO=false
cd "$(dirname "$0")"
if [ "${1:-}" = mutate ]; then
    shift
    exec bash oracle/sample.sh "$@"
fi
if [ "${1:-}" = styles ]; then
    exec python3 -B oracle/style_stress.py
fi
exec python3 -B oracle/check.py "$@"
