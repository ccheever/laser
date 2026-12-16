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
case "${1:-}" in
    "")
        python3 -B holds/oracle/check.py delivery
        python3 -B holds/oracle/check.py
        exec python3 -B holds/oracle/adapter/traces.py ;;
    traces) exec python3 -B holds/oracle/adapter/traces.py ;;
    bench|join|audit|delivery) exec python3 -B holds/oracle/check.py "$@" ;;
    *) echo "usage: ./check.sh [bench|join|audit|delivery|traces]" >&2; exit 2 ;;
esac
