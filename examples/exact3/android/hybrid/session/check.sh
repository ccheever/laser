#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
group="$(basename "$PWD")"
cd ..
export TMPDIR="$CARGO_TARGET_DIR/android_hybrid/groups/$group"
if [[ "${1:-}" == sweep ]]; then export TMPDIR="$TMPDIR/sweep"; fi
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_TEST_DEBUG=0
if [[ -z "${RUST_TREE:-}" && -n "${LANE_ROOT:-}" ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
if [[ "${1:-}" == bench ]]; then
    python3 oracle/group.py "$group" build
    python3 "$group/oracle/bench.py"
fi
case "${1:-check}" in
    variants|joined) exec python3 "$group/oracle/matrix.py" "$group" "$@" ;;
    check|audit|sweep) exec python3 "$group/oracle/verify.py" "$group" "$@" ;;
esac
exec python3 oracle/group.py "$group" "$@"
