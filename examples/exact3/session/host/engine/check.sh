#!/bin/bash
set -eu
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?}/rust}"
if [[ ${1:-} == pair ]]; then exec python3 -B oracle/pair.py; fi
exec python3 -B oracle/run.py "$@"
