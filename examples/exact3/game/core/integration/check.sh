#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_PROFILE_RELEASE_LTO=false PYTHONDONTWRITEBYTECODE=1
export TMPDIR="$(mktemp -d "$CARGO_TARGET_DIR/integration.XXXXXXXX")"
echo "Results in $TMPDIR"
exec python3 oracle/check.py "${1:-check}"
