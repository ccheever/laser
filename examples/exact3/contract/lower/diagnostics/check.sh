#!/usr/bin/env bash
set -eu
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export CARGO_PROFILE_RELEASE_LTO=false RUST_TEST_THREADS=2
unset PYTHONOPTIMIZE
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
