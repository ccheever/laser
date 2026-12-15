#!/bin/sh
set -eu
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
if [ -z "${RUST_TREE:-}" ] && [ -n "${LANE_ROOT:-}" ]; then
    export RUST_TREE="$LANE_ROOT/rust"
fi
exec python3 oracle/check.py "$@"
