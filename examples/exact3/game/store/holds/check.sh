#!/bin/bash
set -eu
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
cd "$(dirname "$0")/.."
if [[ "${1:-}" == --joined ]]; then
    exec python3 -B oracle/section.py holds "$2"
fi
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?}/rust}"
exec python3 -B holds/oracle/check.py "$@"
