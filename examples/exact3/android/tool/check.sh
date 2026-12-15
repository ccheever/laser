#!/bin/sh
set -eu
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_RELEASE_LTO=false
if [ "${1:-}" = sdk ]; then exec python3 -B oracle/sdk.py; fi
exec python3 -B oracle/check.py "$@"
