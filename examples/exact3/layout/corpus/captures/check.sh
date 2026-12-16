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
export TMPDIR="${CARGO_TARGET_DIR:?}/layout-corpus${LC_GATE_SLOT:+-slot-${LC_GATE_SLOT}}-captures"
mkdir -p "$TMPDIR"
ulimit -c 0
export PYTHONPATH="$PWD/oracle"
if [[ ${1:-} == rotation ]]; then exec python3 -B captures/oracle/rotation.py; fi
exec python3 -B captures/oracle/run.py "$@"
