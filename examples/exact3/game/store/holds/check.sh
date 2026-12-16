#!/bin/bash
set -eu
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    # Honor explicit checkout-independent build paths.
    target=${CARGO_TARGET_DIR:-}
    cache=${LASER_CACHE_DIR:-}
    source "$LANE_ROOT/lane-env.sh"
    export CARGO_TARGET_DIR="${target:-$CARGO_TARGET_DIR}"
    export LASER_CACHE_DIR="${cache:-$LASER_CACHE_DIR}"
fi
cd "$(dirname "$0")/.."
if [[ "${1:-}" == --joined ]]; then
    exec python3 -B oracle/section.py holds "$2"
fi
case "${1:-}" in
    audit|join|traces) ;;
    *) export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?set RUST_TREE}/rust}" ;;
esac
case "${1:-}" in
    "")
        python3 -B holds/oracle/check.py delivery
        python3 -B holds/oracle/check.py
        exec python3 -B holds/oracle/adapter/traces.py ;;
    traces) exec python3 -B holds/oracle/adapter/traces.py ;;
    bench|join|audit|delivery|lending) exec python3 -B holds/oracle/check.py "$@" ;;
    *) echo "usage: ./check.sh [bench|join|audit|delivery|lending|traces]" >&2; exit 2 ;;
esac
