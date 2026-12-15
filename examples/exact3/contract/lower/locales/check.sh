#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
case "${1:-}" in
    replay|k-only) ;;
    *) : "${RUST_TREE:?}" ;;
esac
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
