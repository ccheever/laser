#!/usr/bin/env bash
set -eu
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
cd "$(dirname "$0")"
if [ "${1:-}" = all ]; then
    ./check.sh
    ./check.sh native
    ./check.sh bench
    exec ./check.sh mutate
fi
export PYTHONDONTWRITEBYTECODE=1
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}"
export TMPDIR="$CARGO_TARGET_DIR/apple-snapshot"
case "${1:-}" in
    native|bench) export TMPDIR="$TMPDIR-$1" ;;
esac
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
exec python3 oracle/check.py "$@"
