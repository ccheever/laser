#!/usr/bin/env bash
set -eu
if [[ -n "${LANE_ROOT:-}" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?set RUST_TREE}/rust}"
unset PYTHONOPTIMIZE
cd "$(dirname "$0")"
source oracle/sdk.sh
python3 -B oracle/run.py "$@"
if [[ "$#" == 0 ]]; then python3 -B oracle/boundary.py; fi
