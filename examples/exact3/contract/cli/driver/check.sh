#!/bin/sh
set -eu
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?set RUST_TREE}/rust}"
: "${CARGO_TARGET_DIR:?}" "${LASER:?}" "${LASER_CACHE_DIR:?}" "${LASER_LEAN_CHECK:?}"
if [ -n "${LANE_ROOT:-}" ]; then export DRIVER_ENV="$LANE_ROOT/lane-env.sh"; fi
export CARGO_NET_OFFLINE=true CARGO_PROFILE_RELEASE_LTO=false PYTHONDONTWRITEBYTECODE=1
export TMPDIR="$CARGO_TARGET_DIR/driver"
mkdir -p "$TMPDIR"
exec python3 -u oracle/check.py "$@"
