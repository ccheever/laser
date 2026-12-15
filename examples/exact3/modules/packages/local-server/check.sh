#!/bin/bash
set -eu
if [ -z "${RUST_TREE:-}" ] && [ -n "${LANE_ROOT:-}" ]; then
    export RUST_TREE="$LANE_ROOT/rust"
fi
cd "$(dirname "$0")"
exec python3 -B oracle/run.py "$@"
