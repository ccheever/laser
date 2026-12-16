#!/bin/bash
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}"
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1 PATH="$HOME/.bun-1.4.5/bin:$PATH"
export CARGO_PROFILE_RELEASE_LTO=false
if [[ "${1:-check}" == bench ]]; then exec python3 oracle/bench.py; fi
mode=${1:-check}
if [[ "$mode" == check && "${RC_JOIN_CHECK:-}" != 1 ]]; then
    latest=$(find ../../../base/snapshot -mindepth 1 -maxdepth 1 -type d | sort | tail -1)
    cmp ../vendor/base/text.lsrk "$latest/text.lsrk"
    echo "Matched base text in $latest"
fi
python3 oracle/keys_group.py "$mode"
if [[ "$mode" == check ]]; then
    python3 oracle/edges.py
    if [[ "${RC_JOIN_CHECK:-}" != 1 ]]; then exec python3 oracle/integrate.py; fi
fi
