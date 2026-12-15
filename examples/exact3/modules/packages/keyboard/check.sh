#!/usr/bin/env bash
set -eu
unset PYTHONOPTIMIZE
if [[ -n "${LANE_ROOT:-}" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
if [[ -z "${RUST_TREE:-}" && -n "${LANE_ROOT:-}" ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
if [[ "${1:-}" != replay ]]; then export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE}}"; fi
exec python3 -B oracle/run.py "$@"
