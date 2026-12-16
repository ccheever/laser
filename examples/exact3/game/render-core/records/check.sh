#!/bin/bash
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
export CARGO_TARGET_DIR="${RC_GROUP_TARGET:-$CARGO_TARGET_DIR}"
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}"
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1 PATH="$HOME/.bun-1.4.5/bin:$PATH"
case "${1:-check}" in
    sweep) exec python3 oracle/units.py sweep "${2:?name of changed module}" ;;
    check)
        unset RECORDS_TRIALS RECORDS_ONLY
        python3 ../oracle/group.py check
        python3 oracle/attach.py
        python3 oracle/units.py check
        python3 oracle/trial.py scissor --wrapping
        if [[ "${RC_JOIN_CHECK:-}" != 1 ]]; then
            exec python3 oracle/adapter/check.py
        fi ;;
    build|bench|smoke|record) exec python3 ../oracle/group.py "$1" ;;
    *) echo 'usage: ./check.sh [check|build|smoke|bench|sweep|record]' >&2; exit 2 ;;
esac
