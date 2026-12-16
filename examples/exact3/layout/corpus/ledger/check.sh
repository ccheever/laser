#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
set -u
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
export CARGO_PROFILE_RELEASE_LTO=false
# Parallel checks of immutable commits must not share generated bindings.
export TMPDIR="${CARGO_TARGET_DIR:?}/layout-corpus${LC_GATE_SLOT:+-slot-${LC_GATE_SLOT}}-ledger"
mkdir -p "$TMPDIR"
ulimit -c 0
export PYTHONPATH="$PWD/oracle"
if [[ ${1:-} == quick ]]; then exec python3 -B ledger/oracle/quick.py "${2:?module}"; fi
if [[ ${1:-} == integration ]]; then exec python3 -B ledger/oracle/integration.py; fi
if [[ ${1:-} == bench ]]; then exec python3 -B ledger/oracle/bench.py; fi
if [[ ${1:-} == harvest ]]; then exec python3 -B ledger/oracle/harvest.py; fi
python3 -B ledger/oracle/run.py "$@"
if [[ ${1:-full} == full ]]; then
    python3 -B ledger/oracle/offline.py record
    python3 -B ledger/oracle/integration.py
    python3 -B ledger/oracle/guard.py record
fi
