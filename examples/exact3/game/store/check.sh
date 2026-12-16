#!/bin/bash
set -eu
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" && "$PWD" == "$LANE_ROOT/laser/examples/exact3/game/store" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export TMPDIR="$LANE_ROOT/scratch"
elif [[ -z "${STORE_STAGED:-}" && "${1:-}" != build ]]; then
    exec python3 oracle/portable.py "$@"
fi
if [[ "${1:-}" = build ]]; then
    [[ $# -eq 1 ]] || { echo 'Usage: ./check.sh build' >&2; exit 2; }
    exec python3 oracle/build.py
fi
if [[ "${1:-}" = groups && -f "$LANE_ROOT/scratch/store-joined-check/checkpoint.json" ]]; then
    python3 oracle/checkpoint.py
    exec python3 oracle/adapter/consumers.py
fi
if [[ "${1:-}" = groups ]]; then shift; fi
if [[ "${1:-}" = audit ]]; then
    shift
    exec python3 oracle/audit.py "$@"
fi
if [[ -z "${1:-}" || "${1:-}" == providers ]]; then
    python3 oracle/providers.py
    if [[ "${1:-}" == providers ]]; then exit 0; fi
fi
if [[ $# -eq 0 ]]; then
    python3 oracle/run.py
    exec python3 oracle/adapter/consumers.py
fi
exec python3 oracle/run.py "$@"
