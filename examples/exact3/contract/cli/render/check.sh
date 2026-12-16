#!/usr/bin/env bash
set -eu
if [ -n "${LANE_ROOT:-}" ] && [ -f "$LANE_ROOT/lane-env.sh" ]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
: "${RUST_TREE:?}" "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
cd "$(dirname "$0")/.."
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false
python3 render/oracle/inputs.py
case "${1:-}" in
    bench) exec python3 -u oracle/check.py bench ;;
    --group|"") ;;
    *) echo "usage: ./check.sh [--group|bench]" >&2; exit 2 ;;
esac
status=0
python3 -u oracle/check.py --group || status=$?
python3 -u render/oracle/cases.py || status=1
python3 -u render/oracle/adapter/flow.py || status=1
if [ "${1:-}" = --group ]; then
    python3 render/oracle/finish.py || status=1
else
    python3 render/oracle/adapter/test_suites.py || status=1
    python3 -u render/oracle/adapter/suites.py || status=1
    python3 render/oracle/finish.py --suites || status=1
fi
exit "$status"
