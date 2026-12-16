#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/web_resources"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_TEST_DEBUG=0
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
if [[ "${1:-}" == audit ]]; then
    shift
    export TMPDIR="$CARGO_TARGET_DIR/resources_audit"
    mkdir -p "$TMPDIR"
    if [[ $# -eq 0 ]]; then
        python3 -B oracle/audit.py || status=$?
        python3 -B oracle/styles.py sweep
        exit "${status:-0}"
    fi
    if [[ $# -eq 1 && $1 == style/prefix.lsrk ]]; then
        python3 -B oracle/pilot.py
        exec python3 -B oracle/styles.py sweep
    fi
    exec python3 -B oracle/audit.py "$@"
fi
if [[ "${1:-}" == record ]]; then exec python3 -B oracle/record.py; fi
exec python3 -B oracle/check.py "$@"
