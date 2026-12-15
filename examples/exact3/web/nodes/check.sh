#!/usr/bin/env bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
cd "$(dirname "${BASH_SOURCE[0]}")"
export TMPDIR="$CARGO_TARGET_DIR/web_nodes"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
python3 -B oracle/check.py "$@"
