#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"/..
export PYTHONDONTWRITEBYTECODE=1
export TMPDIR="$CARGO_TARGET_DIR/android_hybrid/shared/check"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
python3 shared/oracle/check.py "$@"
if [[ -f effects/join.txt ]]; then
    python3 shared/oracle/effects_join.py
fi
