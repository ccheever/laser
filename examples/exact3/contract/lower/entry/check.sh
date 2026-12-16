#!/bin/bash
set -eu
cd "$(dirname "$0")"
: "${RUST_TREE:=$LANE_ROOT/rust}"
export RUST_TREE
exec python3 -B oracle/check.py "$@"
