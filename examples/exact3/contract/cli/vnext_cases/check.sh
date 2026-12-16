#!/usr/bin/env bash
set -eu
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
  source "$LANE_ROOT/lane-env.sh"
  export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
: "${RUST_TREE:?}" "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1 TMPDIR="$CARGO_TARGET_DIR/vnext-work"
if [[ "${1:-}" == bench ]]; then export TMPDIR="$TMPDIR/bench-work"; fi
mkdir -p "$TMPDIR"
python3 ../../../base/refresh.py vendor/base
exec python3 -u oracle/check.py "$@"
