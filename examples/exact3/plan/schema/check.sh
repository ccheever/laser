#!/usr/bin/env bash
set -e
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -u -o pipefail
cd "$(dirname "$0")"
if [[ -n "${LANE_ROOT:-}" ]]; then
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}" TMPDIR="$LANE_ROOT/scratch"
fi
export PYTHONDONTWRITEBYTECODE=1
exec python3 oracle/check.py "$@"
