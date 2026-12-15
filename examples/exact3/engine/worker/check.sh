#!/bin/bash
set -eu
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
export TMPDIR="${CARGO_TARGET_DIR:?}/worker-check"
mkdir -p "$TMPDIR" "${LASER_CACHE_DIR:?}"
exec python3 oracle/check.py "$@"
