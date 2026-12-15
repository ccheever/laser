#!/usr/bin/env bash
set -eu
if [ -n "${LANE_ROOT:-}" ]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
cd "$(dirname "$0")"
case "${1:-}" in
    ""|isolated|integrate)
        result=0
        python3 -B oracle/check.py "$@" || result=$?
        if [ "${1:-}" != isolated ]; then
            python3 -B oracle/children.py
        fi
        python3 -B oracle/audit.py "$@"
        exit "$result" ;;
esac
exec python3 -B oracle/check.py "$@"
