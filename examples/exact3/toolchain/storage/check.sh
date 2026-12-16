#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
: "${CARGO_TARGET_DIR:?}" "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}"
if [ -z "${RUST_TREE:-}" ] && [ -n "${LANE_ROOT:-}" ]; then export RUST_TREE="$LANE_ROOT/rust"; fi
if [ -z "${RUST_TREE:-}" ] && [ -n "${EXACT3_BASE:-}" ]; then export RUST_TREE="$EXACT3_BASE"; fi
export XTC_SDK="${XTC_SDK-${SDKROOT:-}}" CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1
mkdir -p "$CARGO_TARGET_DIR/xtc/storage/tmp"
# Keep session socket names short on Darwin. A short link can point
# into the same scratch tree as all other temporary files.
export XTC_SESSION_TMP="${XTC_SESSION_TMP:-${LANE_ROOT:-$CARGO_TARGET_DIR}/scratch}"
mkdir -p "$XTC_SESSION_TMP"
export TMPDIR="$CARGO_TARGET_DIR/xtc/storage/tmp"
case "${1:-full}" in
    full)
        python3 -B storage/oracle/check.py full
        python3 -B storage/oracle/check.py edges
        exec python3 -B storage/oracle/finish.py ;;
    *) exec python3 -B storage/oracle/check.py "$@" ;;
esac
