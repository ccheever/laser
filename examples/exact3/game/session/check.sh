#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
: "${CARGO_TARGET_DIR:?set a scratch target directory}"
export CARGO_PROFILE_RELEASE_LTO=false
export SESSION_RESULTS="${SESSION_RESULTS:-$CARGO_TARGET_DIR/game-session-check}"
mkdir -p "$SESSION_RESULTS"
if [ "${1:-}" = guards ]; then exec python3 -B oracle/guards.py; fi
if [ "${1:-}" = kmutate ]; then
    name=${2%.lsrk}
    [[ "$name" =~ ^[a-z]+$ ]] && test -f "$name.lsrk" || exit 2
    mkdir -p "$SESSION_RESULTS/kmutate"
    export TMPDIR="$SESSION_RESULTS"
    exec kmutate "$name.lsrk" --root . --run "python3 -B oracle/recheck.py $name" \
        --out "$SESSION_RESULTS/kmutate/$name.tsv" --timeout 90
fi
python3 -B oracle/check.py "$@"
if [ "$#" -eq 0 ]; then
    python3 -B oracle/guards.py
    python3 -B oracle/audit.py
fi
