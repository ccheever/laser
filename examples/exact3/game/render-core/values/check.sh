#!/bin/bash
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}"
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export TMPDIR="$CARGO_TARGET_DIR"
mode=${1:-check}
case "$mode" in
    smoke|build|bench|record|check) ;;
    *) echo 'usage: ./check.sh [smoke|build|bench|record|check]' >&2; exit 2 ;;
esac
if [[ "${RC_JOIN_CHECK:-}" != 1 ]]; then
    python3 oracle/providers_check.py
fi
python3 ../oracle/group.py "$mode"
if [[ "$mode" == check && "${RC_JOIN_CHECK:-}" != 1 ]]; then
    python3 oracle/integration.py
fi
