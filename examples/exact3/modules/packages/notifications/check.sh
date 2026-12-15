#!/bin/sh
set -eu
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
export CARGO_PROFILE_RELEASE_LTO=false
if [ -z "${RUST_TREE:-}" ]; then
  if [ -n "${LANE_ROOT:-}" ]; then RUST_TREE="$LANE_ROOT/rust"; else RUST_TREE="${EXACT3_BASE:?}"; fi
fi
export RUST_TREE
python3 ../../../base/refresh.py vendor/base
exec python3 oracle/run.py "$@"
