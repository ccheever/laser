#!/usr/bin/env bash
set -eu
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false
if [[ "${1:-}" == audit ]]; then
    shift
    exec python3 -u oracle/audit.py "$@"
fi
if [[ "${1:-}" == --k-only ]]; then
    unset RUST_TREE EXACT3_BASE
    exec python3 -u oracle/standalone.py
fi
: "${RUST_TREE:?}"
if [[ "${1:-}" == trace ]]; then shift; exec python3 -u oracle/trace.py "$@"; fi
if [[ "$#" -eq 0 ]]; then
    result=0
    env -u RUST_TREE -u EXACT3_BASE python3 -u oracle/standalone.py || result=$?
    python3 -u oracle/check.py || result=$?
    python3 -u oracle/trace.py --suites || result=$?
    exit "$result"
fi
exec python3 -u oracle/check.py "$@"
