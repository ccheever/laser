#!/bin/sh
set -eu
cd "$(dirname "$0")"
export CARGO_PROFILE_RELEASE_LTO=false PYTHONDONTWRITEBYTECODE=1
: "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export TMPDIR="$(dirname "$CARGO_TARGET_DIR")/registry-tmp"
mkdir -p "$TMPDIR"
if [ "$#" -eq 0 ]; then python3 -B oracle/seeded.py; fi
python3 oracle/check.py "$@"
if [ "$#" -eq 0 ]; then
    python3 -B oracle/consumer.py
    python3 -B oracle/controls.py
fi
