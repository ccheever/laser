#!/bin/bash
set -eu
cd "$(dirname "$0")"
: "${RUST_TREE:=$LANE_ROOT/rust}"
export RUST_TREE
if [ "$#" -gt 0 ]; then exec python3 -B oracle/check.py "$@"; fi
python3 -B oracle/check.py constants
python3 -B oracle/check.py
exec python3 -B oracle/report.py
