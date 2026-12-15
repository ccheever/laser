#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export CARGO_NET_OFFLINE=true
export TMPDIR="$CARGO_TARGET_DIR/loop/tmp"
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py "$@"
