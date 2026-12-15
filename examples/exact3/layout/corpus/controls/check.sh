#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
set -u
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
# Parallel checks of immutable commits must not share generated bindings.
export TMPDIR="${CARGO_TARGET_DIR:?}/layout-corpus${LC_GATE_SLOT:+-slot-${LC_GATE_SLOT}}-controls"
mkdir -p "$TMPDIR"
ulimit -c 0
export PYTHONPATH="$PWD/oracle"
python3 -B controls/oracle/run.py "$@"
if [[ ${1:-full} == full ]]; then python3 -B controls/oracle/offline.py record; fi
