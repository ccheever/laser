#!/usr/bin/env bash
set -eu
unset PYTHONOPTIMIZE
if [[ -n "${LANE_ROOT:-}" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?set RUST_TREE}/rust}"
exec python3 -B oracle/run.py "$@"
