#!/bin/sh
set -eu
cd "$(dirname "$0")"
: "${CARGO_TARGET_DIR:?}" "${LASER:?}" "${LASER_CACHE_DIR:?}" "${LASER_LEAN_CHECK:?}"
mkdir -p "$CARGO_TARGET_DIR/xtc/tmp"
export CARGO_NET_OFFLINE=true
export TMPDIR="$CARGO_TARGET_DIR/xtc/tmp" PYTHONDONTWRITEBYTECODE=1
export XTC_SDK="${SDKROOT:-}"
exec python3 -B oracle/check.py "$@"
