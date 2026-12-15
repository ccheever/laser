#!/bin/bash
set -eu
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
cd "$(dirname "$0")/.."
mkdir -p "$CARGO_TARGET_DIR"
export TMPDIR="$(cd "$CARGO_TARGET_DIR" && pwd)" PYTHONDONTWRITEBYTECODE=1
if [[ "${1:-}" == refresh ]]; then
    python3 geometry/oracle/suite.py
else
    python3 geometry/oracle/suite.py "$@"
fi
if [[ "${1:-}" != build && "${1:-}" != bench ]]; then
    cd geometry
    exec python3 oracle/full/check.py "$@"
fi
