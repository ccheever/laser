#!/usr/bin/env bash
set -eu
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR"
export TMPDIR="$(cd "$CARGO_TARGET_DIR" && pwd)" PYTHONDONTWRITEBYTECODE=1
cd "$(dirname "$0")"
if [[ "$#" == 1 && "$1" == audit ]]; then exec python3 oracle/audit.py; fi
exec python3 oracle/check.py "$@"
