#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export CORE="$(cd .. && pwd)" PYTHONDONTWRITEBYTECODE=1
export TMPDIR="$CARGO_TARGET_DIR/core-work"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
exec python3 -u check.py "$@"
