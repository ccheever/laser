#!/bin/bash
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
export CARGO_TARGET_DIR="${RC_GROUP_TARGET:-$CARGO_TARGET_DIR}"
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}"
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1 PATH="$HOME/.bun-1.4.5/bin:$PATH"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
mode=${1:-check}
if [[ "$mode" != integration ]]; then
    python3 ../oracle/group.py "$mode"
    if [[ "$mode" != bench ]]; then python3 oracle/owner_check.py "$mode"; fi
fi
if [[ "$mode" == integration || ( "$mode" == check && "${RC_JOIN_CHECK:-}" != 1 ) ]]; then
    python3 oracle/integration.py
fi
