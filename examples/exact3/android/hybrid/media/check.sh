#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
group="$(basename "$PWD")"
cd ..
export TMPDIR="$CARGO_TARGET_DIR/android_hybrid/groups/$group"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_TEST_DEBUG=0
if [[ -z "${RUST_TREE:-}" && -n "${LANE_ROOT:-}" ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
if [[ "${1:-}" == mutant ]]; then exec python3 media/oracle/mutant.py "$2"; fi
if [[ "${1:-}" == paired ]]; then exec python3 media/oracle/paired.py; fi
if [[ "${1:-}" == contracts ]]; then exec python3 media/oracle/contracts/run.py; fi
if [[ "${1:-}" == windows ]]; then exec python3 media/oracle/window_check.py full; fi
if [[ "${1:-}" == influence ]]; then exec python3 media/oracle/influence.py "${@:2}"; fi
if [[ "${1:-}" == quick ]]; then
    PYTHONPATH="$PWD/oracle" python3 -c 'import group as g; g.harvest(); print(g.metrics.read_text())' media quick
    exit
fi
if [[ $# -eq 0 || "$1" == audit ]]; then
    python3 media/oracle/verify.py "$group"
    python3 media/oracle/window_check.py full
    python3 media/oracle/influence.py
    python3 media/oracle/paired.py
    python3 media/oracle/contracts/run.py
    python3 media/oracle/receipt.py
else
    exec python3 oracle/group.py "$group" "$@"
fi
