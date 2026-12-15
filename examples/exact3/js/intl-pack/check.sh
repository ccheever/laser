#!/usr/bin/env bash
set -eu
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
python3 ../api/oracle/check.py "$@"
if [[ $# == 0 ]]; then python3 ../api/oracle/assets.py; fi
