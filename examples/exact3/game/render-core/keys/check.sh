#!/bin/bash
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}"
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1 PATH="$HOME/.bun-1.4.5/bin:$PATH"
export CARGO_PROFILE_RELEASE_LTO=false
if [[ "${1:-check}" == check && "${RC_JOIN_CHECK:-}" != 1 ]]; then
    python3 ../oracle/group.py check
    exec python3 oracle/integrate.py
fi
python3 ../oracle/group.py "${1:-check}"
