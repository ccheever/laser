#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
group="$(basename "$PWD")"
cd ..
export TMPDIR="$CARGO_TARGET_DIR/android_hybrid/groups/$group"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_TEST_DEBUG=0
if [[ -z "${RUST_TREE:-}" && -n "${LANE_ROOT:-}" ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
if [[ "${1:-}" == build ]]; then python3 "$group/oracle/launch.py"; fi
case "${1:-check}" in
    trial|sweep)
        exec python3 "$group/oracle/trials.py" "${1/trial/try}" "${2:?name one edited K subject}" ;;
    check|audit) exec python3 "$group/oracle/verify.py" "$group" "$@" ;;
esac
exec python3 oracle/group.py "$group" "$@"
