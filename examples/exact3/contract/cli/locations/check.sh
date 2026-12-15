#!/usr/bin/env bash
set -eu
if [ -n "${LANE_ROOT:-}" ] && [ -f "$LANE_ROOT/lane-env.sh" ]; then
    source "$LANE_ROOT/lane-env.sh"
    if [ -z "${RUST_TREE:-}" ]; then export RUST_TREE="$LANE_ROOT/rust"; fi
fi
cd "$(dirname "$0")"
export CARGO_PROFILE_RELEASE_LTO=false PYTHONDONTWRITEBYTECODE=1
if [ "$#" -eq 0 ]; then
    python3 -u oracle/check.py
    exec python3 -u oracle/integrate.py
fi
case "$1" in
    audit) shift; exec ./oracle/audit.sh "$@" ;;
    integration) exec python3 -u oracle/integrate.py ;;
    differential|build|bench|replay|capture) exec python3 -u oracle/check.py "$@" ;;
    *) echo "Unknown check $1" >&2; exit 2 ;;
esac
