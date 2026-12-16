#!/bin/bash
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
export CARGO_TARGET_DIR="${RC_GROUP_TARGET:-$CARGO_TARGET_DIR}"
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}"
export CARGO_PROFILE_RELEASE_LTO=false
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1 PATH="$HOME/.bun-1.4.5/bin:$PATH"
if [[ "${1:-check}" == check && "${RC_JOIN_CHECK:-}" != 1 ]]; then
    exec ../check.sh
fi
python3 ../oracle/group.py "${1:-check}"
