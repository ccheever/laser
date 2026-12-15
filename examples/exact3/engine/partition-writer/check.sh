#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -u
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?}/rust}"
export TMPDIR="$(dirname "$CARGO_TARGET_DIR")"
export PYTHONDONTWRITEBYTECODE=1
if [[ ${1:-} == audit ]]; then
    python3 oracle/check.py quick
    exec python3 oracle/audit.py
fi
exec python3 oracle/check.py "$@"
