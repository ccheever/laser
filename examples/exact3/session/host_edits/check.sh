#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
source ../checks/environment.sh
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
case "${1:-all}" in
    joined)
        python3 oracle/join.py
        exec python3 oracle/join_replay.py ;;
    mutations)
        python3 oracle/sweep.py
        python3 oracle/recheck.py messages
        exec python3 oracle/recheck.py splice ;;
    all)
        python3 oracle/run.py "$@"
        exec python3 oracle/overflow.py host_k ;;
    overflow)
        python3 oracle/run.py k-only
        exec python3 oracle/overflow.py host_portable ;;
    k-only|bench|replay|portable|differential) exec python3 oracle/run.py "$@" ;;
    *) echo "Unknown check '$1'" >&2; exit 2 ;;
esac
