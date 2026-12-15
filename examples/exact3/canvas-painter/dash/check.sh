#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export TMPDIR="$(dirname "$CARGO_TARGET_DIR")"
mkdir -p "$TMPDIR"
export PYTHONDONTWRITEBYTECODE=1 PYTHONOPTIMIZE=0 CFLAGS=-ffp-contract=off
exec python3 -u oracle/check.py "$@"
