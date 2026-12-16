#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR/xtc/shared/tmp"
export TMPDIR="$CARGO_TARGET_DIR/xtc/shared/tmp" PYTHONDONTWRITEBYTECODE=1
exec python3 -B oracle/shared.py authenticated "$@"
