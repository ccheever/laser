#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}"
if [[ $# == 1 && $1 == build ]]; then
    exec python3 -B "$(dirname "$0")/oracle/build.py"
fi
: "${CARGO_TARGET_DIR:?}" "${RUST_TREE:?}"
# The release rlibs also link into standalone rustc drivers.
export CARGO_PROFILE_RELEASE_LTO=false
# Each adapter has its own Cargo fingerprint. Keep test assertions
# enabled while avoiding repeated copies of dependency debug symbols.
export CARGO_PROFILE_TEST_DEBUG="${CARGO_PROFILE_TEST_DEBUG:-0}"
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
