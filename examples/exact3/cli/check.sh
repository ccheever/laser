#!/bin/sh
set -eu
cd "$(dirname "$0")"
: "${CARGO_TARGET_DIR:?}" "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}"
export CARGO_PROFILE_RELEASE_LTO=false CARGO_NET_OFFLINE=true
export TMPDIR="$CARGO_TARGET_DIR/xcli/tmp"
if [ -n "${LANE_ROOT:-}" ]; then
    export XCLI_TEST_TMPDIR="${XCLI_TEST_TMPDIR:-$LANE_ROOT/scratch/tmp}"
fi
mkdir -p "$TMPDIR"
exec python3 -B oracle/run.py "$@"
