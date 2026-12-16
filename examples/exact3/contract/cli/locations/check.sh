#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export CARGO_PROFILE_RELEASE_LTO=false PYTHONDONTWRITEBYTECODE=1
if [ "$#" -eq 0 ]; then
    python3 -u oracle/check.py
    failed=0
    python3 -u oracle/integrate.py || failed=1
    python3 -u oracle/corpus.py || failed=1
    python3 -u oracle/reach.py || failed=1
    ./oracle/audit.sh || failed=1
    python3 -u oracle/definition_audit.py || failed=1
    exit "$failed"
fi
case "$1" in
    audit) shift; ./oracle/audit.sh "$@"; exec python3 -u oracle/definition_audit.py ;;
    reach) exec python3 -u oracle/reach.py ;;
    corpus) exec python3 -u oracle/corpus.py ;;
    integration) exec python3 -u oracle/integrate.py ;;
    directed|differential|build|bench|replay|capture) exec python3 -u oracle/check.py "$@" ;;
    *) echo "Unknown check $1" >&2; exit 2 ;;
esac
