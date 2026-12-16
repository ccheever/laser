#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ ${KS_JOINED_CHECK:-} == 1 ]]; then
    exec python3 -B lengths/oracle/run.py --joined
fi
if [[ ${1:-} == joined ]]; then
    export KS_GROUP=lengths
    shift
    exec ./check.sh "$@"
fi
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
export TMPDIR="$CARGO_TARGET_DIR/lengths-tmp" CARGO_PROFILE_RELEASE_LTO=false
mkdir -p "$TMPDIR/bin" "$LASER_CACHE_DIR"
if command -v llvm-ar >/dev/null; then
    ln -sf "$(command -v llvm-ar)" "$TMPDIR/bin/ar"
    export PATH="$TMPDIR/bin:$(dirname "$(command -v llvm-ar)"):$PATH"
fi
exec python3 -B lengths/oracle/lane.py "$@"
