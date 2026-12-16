#!/usr/bin/env bash
set -eu
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
if [[ ${1:-} == sweep ]]; then shift; exec python3 -B oracle/sweep.py "$@"; fi
exec python3 -B oracle/check.py "$@"
