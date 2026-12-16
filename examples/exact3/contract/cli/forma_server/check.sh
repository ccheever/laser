#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}"
exec python3 -u oracle/check.py "$@"
