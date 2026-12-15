#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
: "${CARGO_TARGET_DIR:?}" "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}"
export XTC_SDK="${XTC_SDK-${SDKROOT:-}}" CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1
mkdir -p "$CARGO_TARGET_DIR/xtc/catalog/tmp"
export TMPDIR="$CARGO_TARGET_DIR/xtc/catalog/tmp"
exec python3 -B catalog/oracle/check.py "$@"
