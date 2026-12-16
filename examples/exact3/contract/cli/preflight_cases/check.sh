#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
: "${CARGO_TARGET_DIR:?}" "${LASER:?}" "${LASER_CACHE_DIR:?}" "${LASER_LEAN_CHECK:?}"
export TMPDIR="$CARGO_TARGET_DIR/preflight_cases"
mkdir -p "$TMPDIR"
python3 -B oracle/check.py "$@"
