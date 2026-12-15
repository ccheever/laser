#!/usr/bin/env bash
set -eu
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export PYTHONDONTWRITEBYTECODE=1
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false
unset WL_TRACE WL_BYPASS PYTHONOPTIMIZE
if [[ "${1:-}" == mutate ]]; then
  shift
  exec python3 -B "$(dirname "$0")/oracle/mutate.py" "$@"
fi
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
