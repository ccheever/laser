#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
: "${CARGO_TARGET_DIR:?}" "${LASER:?}" "${LASER_CACHE_DIR:?}" "${LASER_LEAN_CHECK:?}" "${RUST_TREE:?}"
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1
export TMPDIR="$CARGO_TARGET_DIR/xtc/payload/tmp" XTC_SDK="${XTC_SDK-${SDKROOT:-}}"
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py payload
