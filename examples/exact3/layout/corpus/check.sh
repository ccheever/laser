#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
set -u
cd "$(dirname "$0")"
export CARGO_NET_OFFLINE=true
# Parallel checks of immutable commits must not share generated bindings.
export TMPDIR="${CARGO_TARGET_DIR:?}/layout-corpus${LC_GATE_SLOT:+-slot-${LC_GATE_SLOT}}"
mkdir -p "$TMPDIR"
ulimit -c 0
python3 -B oracle/vendor.py
if [[ $# == 0 || ${1:-} == joined || ${1:-} == providers ]]; then
    mkdir -p "$TMPDIR/providers"
    TMPDIR="$TMPDIR/providers" python3 -B oracle/providers.py
    if [[ ${1:-} == providers ]]; then exit 0; fi
fi
if [[ ${1:-} == joined ]]; then exec python3 -B oracle/aggregate.py joined; fi
if [[ $# != 0 ]]; then exec python3 -B oracle/check.py "$@"; fi
# An implementation failure must remain visible even with a red upstream suite.
status=0
python3 -B oracle/check.py || status=$?
if [[ $status == 0 || $status == 3 ]]; then
    python3 -B oracle/observer.py || status=$?
fi
LC_LEAD_STATUS="$status" python3 -B oracle/aggregate.py || status=1
exit "$status"
