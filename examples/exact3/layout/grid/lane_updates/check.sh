#!/bin/bash
set -eu
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
cd "$(dirname "$0")/.."
mkdir -p "$CARGO_TARGET_DIR"
export TMPDIR="$(cd "$CARGO_TARGET_DIR" && pwd)" PYTHONDONTWRITEBYTECODE=1
exec python3 lane_updates/oracle/suite.py "$@"
