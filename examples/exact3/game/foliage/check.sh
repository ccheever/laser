#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?}/rust}"
exec python3 -B oracle/run.py "$@"
