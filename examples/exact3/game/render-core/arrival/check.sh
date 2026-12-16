#!/bin/bash
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
export CARGO_TARGET_DIR="${RC_GROUP_TARGET:-$CARGO_TARGET_DIR}"
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}"
export CARGO_PKG_NAME=exact-game-render-core CARGO_PROFILE_RELEASE_LTO=false
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1 PATH="$HOME/.bun-1.4.5/bin:$PATH"

case "${1:-check}" in
    focused) python3 oracle/integrate.py focused ;;
    sweep)
        run=$(python3 oracle/standalone.py smoke)
        echo "$run"
        python3 oracle/sweep.py "$(echo "$run" | sed -n 's/^Logs in //p')"
        ;;
    check)
        python3 oracle/standalone.py check
        python3 oracle/sweep.py
        if [[ "${RC_JOIN_CHECK:-}" != 1 ]]; then python3 oracle/integrate.py; fi
        ;;
    bench)
        run=$(python3 oracle/standalone.py bench)
        echo "$run"
        python3 oracle/memory.py "$(echo "$run" | sed -n 's/^Logs in //p')"
        ;;
    record|smoke|build) python3 oracle/standalone.py "$1" ;;
    *) echo 'usage: ./check.sh [focused|sweep|bench|build|smoke|record]' >&2; exit 2 ;;
esac
