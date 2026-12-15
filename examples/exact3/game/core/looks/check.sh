#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export PYTHONDONTWRITEBYTECODE=1
export TMPDIR=$(mktemp -d "$CARGO_TARGET_DIR/looks.XXXXXXXX")
echo "Results in $TMPDIR"
exec python3 "$(dirname "$0")/oracle/check.py" "${1:-check}"
