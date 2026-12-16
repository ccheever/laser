#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
: "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}" "${LASER_LEAN_CHECK:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export TMPDIR="$CARGO_TARGET_DIR/" PYTHONDONTWRITEBYTECODE=1
# Retain debug assertions without optimizing the whole development graph.
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_DEV_OPT_LEVEL=0
exec python3 oracle/check.py "$@"
