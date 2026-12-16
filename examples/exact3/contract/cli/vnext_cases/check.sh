#!/usr/bin/env bash
set -eu
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
  source "$LANE_ROOT/lane-env.sh"
fi
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}" "${K_PIN:?}"
case "${1:-}" in
  k-only|sweep|bench) mode="$1" ;;
  "") mode=full; : "${RUST_TREE:?point RUST_TREE at the pinned reference}" "${EXACT3_PIN:?}" ;;
  *) echo 'usage: check.sh [k-only|sweep|bench]' >&2; exit 2 ;;
esac
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1 TMPDIR="$CARGO_TARGET_DIR/vnext-audit/$mode"
export CARGO_PROFILE_RELEASE_LTO=false
mkdir -p "$TMPDIR"
python3 ../../../base/refresh.py vendor/base
exec python3 -u oracle/check.py "$@"
