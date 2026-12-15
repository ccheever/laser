#!/bin/sh
set -eu
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1 TMPDIR="${CARGO_TARGET_DIR:?}/aim"
export CARGO_PROFILE_RELEASE_LTO=false RUST_BACKTRACE=0
mkdir -p "$TMPDIR" "${LASER_CACHE_DIR:?}"
if [ "${1:-}" = audit ]; then
  ./oracle/mutate.sh
fi
exec python3 oracle/check.py "$@"
