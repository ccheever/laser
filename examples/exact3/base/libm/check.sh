#!/bin/sh
set -eu
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?}/rust}"
export PYTHONDONTWRITEBYTECODE=1
exec python3 oracle/run.py "$@"
