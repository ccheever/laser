#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then
    target="${CARGO_TARGET_DIR:-}"
    source "$LANE_ROOT/lane-env.sh"
    export CARGO_TARGET_DIR="${target:-$CARGO_TARGET_DIR}"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
cd "$(dirname "$0")"
export TMPDIR="${CARGO_TARGET_DIR:?}/canvas-work"
mkdir -p "$TMPDIR"
export CARGO_NET_OFFLINE=true
exec python3 -B oracle/check.py "$@"
