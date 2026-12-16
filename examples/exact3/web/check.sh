#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="$CARGO_TARGET_DIR/webcheck"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
export CARGO_NET_OFFLINE=true
if [[ $# -eq 0 ]]; then set -- check; fi
case "$1" in
    build) python3 -B oracle/build.py ;;
    check|joined|groups) python3 -B oracle/combined.py "$@" ;;
    interfaces) python3 -B oracle/interfaces.py ;;
    *) python3 -B oracle/check.py "$@" ;;
esac
