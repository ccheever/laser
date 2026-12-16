#!/bin/sh
set -eu
cd "$(dirname "$0")"
: "${CARGO_TARGET_DIR:?}" "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}"
export CARGO_PROFILE_RELEASE_LTO=false CARGO_NET_OFFLINE=true
export TMPDIR="$CARGO_TARGET_DIR/xcli/tmp"
if [ -n "${LANE_ROOT:-}" ]; then
    export XCLI_TEST_TMPDIR="${XCLI_TEST_TMPDIR:-$LANE_ROOT/scratch/tmp}"
fi
mkdir -p "$TMPDIR"
case "${1:-all}" in
    process-bench) exec python3 -B oracle/process_bench.py ;;
    bench)
        python3 -B oracle/run.py bench
        ./parse/check.sh bench
        ./catalog/check.sh bench
        ./fix/check.sh bench
        ./admission/check.sh bench
        ./release/check.sh bench
        ./launch/check.sh bench
        ./dev/check.sh bench
        ./feedback/check.sh bench
        exec ./process/check.sh bench ;;
    join) exec python3 -B oracle/join.py join ;;
    all|k)
        rc=0
        python3 -B oracle/join.py "${1:-all}" || rc=$?
        python3 -B oracle/run.py "$@" || rc=$?
        exit "$rc" ;;
    *) exec python3 -B oracle/run.py "$@" ;;
esac
