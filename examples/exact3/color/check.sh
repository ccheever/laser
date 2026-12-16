#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
unset PYTHONOPTIMIZE
export PYTHONDONTWRITEBYTECODE=1
export COLOR_BUILD="$CARGO_TARGET_DIR/color-check"
export TMPDIR="$COLOR_BUILD/tmp"
mkdir -p "$COLOR_BUILD"/{native,library,logs,tmp} "$LASER_CACHE_DIR"
case "${1:-}" in
    shared) [[ $# == 1 ]] || exit 2; exec python3 oracle/shared_check.py ;;
    ""|k) python3 oracle/shared_check.py ;;
esac
exec python3 oracle/run.py "$@"
