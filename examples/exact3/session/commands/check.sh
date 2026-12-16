#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -f "${LANE_ROOT:-}/lane-env.sh" ]]; then
    target=${CARGO_TARGET_DIR:-}
    source "$LANE_ROOT/lane-env.sh"
    export CARGO_TARGET_DIR="${target:-$CARGO_TARGET_DIR}"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
export PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true CARGO_PROFILE_RELEASE_LTO=false
if [[ "${1:-}" = joined ]]; then exec python3 oracle/join.py; fi
if [[ "${1:-all}" = all ]]; then python3 oracle/order.py; fi
python3 oracle/check.py "$@"
