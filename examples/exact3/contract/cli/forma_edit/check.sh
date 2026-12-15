#!/usr/bin/env bash
set -eu
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
    work=$(mktemp -d)
    export CARGO_TARGET_DIR="$work/target"
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
mkdir -p "$LASER_CACHE_DIR" "$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd)"
if [[ "${1:-}" != --k-only && "${1:-}" != audit && -n "$RUST_TREE" ]]; then export RUST_TREE="$(cd "$RUST_TREE" && pwd)"; fi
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
    phase() {
        local code=0
        "$@" || code=$?
        if [[ "$code" -ne 0 && ( "$code" -ne 2 || "$result" -eq 0 ) ]]; then result=$code; fi
    }
    phase env -u RUST_TREE -u EXACT3_BASE python3 -u oracle/standalone.py
    phase python3 -u oracle/check.py
    phase python3 -u oracle/trace.py --suites
    exit "$result"
fi
exec python3 -u oracle/check.py "$@"
