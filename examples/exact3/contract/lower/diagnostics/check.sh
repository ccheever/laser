#!/usr/bin/env bash
set -eu
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export RUST_TREE=${RUST_TREE:-$LANE_ROOT/rust}
export CARGO_PROFILE_RELEASE_LTO=false RUST_TEST_THREADS=2
unset PYTHONOPTIMIZE CD_BYPASS CD_TRACE CD_PROTOCOL CD_CAPTURE WL_BYPASS WN_BYPASS WC_BYPASS
if [[ "${1:-}" == mutate ]]; then shift; exec python3 -B "$(dirname "$0")/oracle/mutate.py" "$@"; fi
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
