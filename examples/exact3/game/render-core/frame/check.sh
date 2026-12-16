#!/bin/bash
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
export CARGO_TARGET_DIR="${RC_GROUP_TARGET:-$CARGO_TARGET_DIR}"
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}"
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1 PATH="$HOME/.bun-1.4.5/bin:$PATH"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
case "${1:-check}" in
    check)
        python3 ../oracle/group.py check
        python3 contracts/runner.py
        if [[ "${RC_JOIN_CHECK:-}" != 1 ]]; then python3 oracle/integrate.py; fi
        python3 oracle/sweep.py
        ;;
    sweep)
        if [[ -n "${2:-}" ]]; then python3 contracts/runner.py sweep "$2"; exit; fi
        log=$(mktemp "$CARGO_TARGET_DIR/frame-sweep.XXXXXXXX")
        python3 ../oracle/group.py smoke | tee "$log"
        python3 oracle/sweep.py "$(sed -n 's/^Logs in //p' "$log")"
        python3 oracle/sweep.py
        ;;
    record|build|bench|smoke) python3 ../oracle/group.py "$1" ;;
    *) echo "usage: ./check.sh [check|sweep|build|bench|smoke|record]" >&2; exit 2 ;;
esac
