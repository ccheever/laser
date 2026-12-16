#!/bin/sh
set -eu
cd "$(dirname "$0")"
: "${LASER:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/lists/tmp"
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py "$@"
