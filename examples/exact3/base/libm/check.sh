#!/bin/sh
set -eu
cd "$(dirname "$0")"
if [ "${1:-}" != platform ]; then
    export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?}/rust}"
fi
export PYTHONDONTWRITEBYTECODE=1
exec python3 oracle/run.py "$@"
