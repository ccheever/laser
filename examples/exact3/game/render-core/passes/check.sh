#!/bin/bash
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
export CARGO_TARGET_DIR="${RC_GROUP_TARGET:-$CARGO_TARGET_DIR}"
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}"
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1 PATH="$HOME/.bun-1.4.5/bin:$PATH"
cmp vendor/passes.lsrk ../shared/contracts/passes.lsrk
if [[ "${RC_JOIN_CHECK:-}" != 1 ]]; then
    cmp vendor/base/merge.lsrk ../../../base/snapshot/007/merge.lsrk
fi
python3 ../oracle/group.py "${1:-check}"
if [[ "${1:-check}" == check && "${RC_JOIN_CHECK:-}" != 1 ]]; then
    python3 oracle/integrate.py
fi
