#!/bin/sh
set -eu
if [ -n "${LANE_ROOT:-}" ]; then export CHECK_SHELL_INIT="$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
: "${LASER:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/lists/tmp"
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py "$@"
