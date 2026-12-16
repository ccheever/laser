#!/bin/bash
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
export CARGO_TARGET_DIR="${RC_GROUP_TARGET:-$CARGO_TARGET_DIR}"
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}"
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
mode=${1:-check}
if [[ "$mode" != integration ]]; then
    log=$(mktemp "$CARGO_TARGET_DIR/sync-log.XXXXXXXX")
    python3 ../oracle/group.py "$mode" | tee "$log"
    if [[ "$mode" != bench ]]; then python3 oracle/owner_check.py "$mode" | tee -a "$log"; fi
    if [[ "$mode" == check ]]; then
        unit=$(sed -n 's/^Logs in //p' "$log" | head -1)
        owner=$(sed -n 's/^Owner checks //p' "$log" | head -1)
        python3 oracle/verify_sweeps.py "$unit" "$owner"
        cmp vendor/game/core/shared/owner.lsrk ../../core/shared/owner.lsrk
        echo "Vendor matches game/core/shared/owner.lsrk"
        python3 oracle/state.py check
    fi
fi
if [[ "$mode" == integration || ( "$mode" == check && "${RC_JOIN_CHECK:-}" != 1 ) ]]; then
    python3 oracle/integration.py
fi
