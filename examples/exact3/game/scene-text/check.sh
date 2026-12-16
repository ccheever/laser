#!/bin/bash
set -eu
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export TMPDIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
export CARGO_TARGET_DIR="$TMPDIR" CARGO_NET_OFFLINE=true CARGO_PROFILE_RELEASE_LTO=false
if [ "${1:-}" = samples ]; then
    exec python3 -B oracle/samples/verify.py
fi
exec python3 -B oracle/check.py "$@"
