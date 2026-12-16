#!/bin/bash
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
export CARGO_TARGET_DIR="${RC_GROUP_TARGET:-$CARGO_TARGET_DIR}"
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}"
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1
export PATH="$HOME/.bun-1.4.5/bin:$PATH"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export TMPDIR="$CARGO_TARGET_DIR"
mode=${1:-check}
case "$mode" in
    bench) python3 ../oracle/group.py bench; exec python3 oracle/integrate.py bench ;;
    integration) exec python3 oracle/integrate.py ;;
    check|build|smoke|record|generated) python3 ../oracle/group.py "$mode" ;;
    *) exit 2 ;;
esac
if [[ "$mode" == check ]]; then
    python3 oracle/contracts.py
    python3 oracle/receipts.py
    if [[ "${RC_JOIN_CHECK:-}" != 1 ]]; then python3 oracle/integrate.py; fi
fi
