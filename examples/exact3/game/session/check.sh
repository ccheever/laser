#!/usr/bin/env bash
set -eu
if [ -n "${LANE_ROOT:-}" ]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
if [ "${1:-}" = guards ]; then exec python3 -B oracle/guards.py; fi
if [ "${1:-}" = kmutate ]; then
    name=${2%.lsrk}
    [[ "$name" =~ ^[a-z]+$ ]] && test -f "$name.lsrk" || exit 2
    run="python3 -B oracle/recheck.py $name"
    if [ -n "${LANE_ROOT:-}" ]; then run='source "$LANE_ROOT/lane-env.sh"; '"$run"; fi
    exec kmutate "$name.lsrk" --root . --run "$run" --out "oracle/kmutate/$name.tsv" --timeout 90
fi
python3 -B oracle/check.py "$@"
if [ "$#" -eq 0 ]; then
    python3 -B oracle/guards.py
    python3 -B oracle/audit.py
fi
