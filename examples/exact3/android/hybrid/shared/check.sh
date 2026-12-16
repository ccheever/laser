#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"/..
export PYTHONDONTWRITEBYTECODE=1
export TMPDIR="$CARGO_TARGET_DIR/android_hybrid/shared/check"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
exec python3 shared/oracle/check.py "$@"
