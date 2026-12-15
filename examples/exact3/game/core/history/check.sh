#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export PYTHONDONTWRITEBYTECODE=1
mkdir -p "$LASER_CACHE_DIR" "$CARGO_TARGET_DIR"
export TMPDIR="$CARGO_TARGET_DIR"
exec python3 "$(dirname "$0")/oracle/check.py" "$@"
