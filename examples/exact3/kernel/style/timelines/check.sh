#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ ${KS_JOINED_CHECK:-} == 1 ]]; then
    exec python3 -B timelines/oracle/run.py --joined
fi
if [[ ${1:-} == combined ]]; then
    export KS_GROUP=timelines
    exec ./check.sh
fi
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
export TMPDIR="$CARGO_TARGET_DIR/timelines-tmp"
mkdir -p "$TMPDIR/bin" "$LASER_CACHE_DIR"
if command -v llvm-ar >/dev/null; then
    ln -sf "$(command -v llvm-ar)" "$TMPDIR/bin/ar"
    export PATH="$TMPDIR/bin:$(dirname "$(command -v llvm-ar)"):$PATH"
fi
if [[ ${1:-} == slice ]]; then
    exec python3 -B timelines/oracle/slice.py
fi
case ${1:-} in
    dependent) exec python3 -B timelines/oracle/dependent.py ;;
    entries) exec python3 -B timelines/oracle/entries.py ;;
    boundaries) exec python3 -B timelines/oracle/boundaries.py ;;
    build|bench) exec python3 -B timelines/oracle/standalone.py "$@" ;;
esac
python3 -B timelines/oracle/standalone.py "$@"
python3 -B timelines/oracle/boundaries.py
python3 -B timelines/oracle/entries.py
exec python3 -B timelines/oracle/dependent.py
