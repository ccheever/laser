#!/bin/bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} && -z ${LASER:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")/.."
if [[ ${KS_JOINED_CHECK:-} == 1 ]]; then
    exec python3 -B svg/oracle/run.py --joined
fi
export KS_GROUP=svg
export K_PIN="${K_PIN:-${LASER_PIN:?Set K_PIN or LASER_PIN}}"
export LASER_PIN="${LASER_PIN:-$K_PIN}"
if [[ ${1:-} == bench ]]; then
    export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
    export RUST_TREE="${RUST_TREE:-$EXACT3_BASE}"
    export CARGO_TARGET_DIR="$CARGO_TARGET_DIR/svg-bench"
    export TMPDIR="$CARGO_TARGET_DIR/tmp"
    mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
    exec python3 -B svg/oracle/bench.py bench
fi
if [[ ${1:-} == combined ]]; then exec ./check.sh; fi
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
export TMPDIR="$CARGO_TARGET_DIR/svg-tmp"
mkdir -p "$TMPDIR/bin" "$LASER_CACHE_DIR"
if command -v llvm-ar >/dev/null; then
    ln -sf "$(command -v llvm-ar)" "$TMPDIR/bin/ar"
    export PATH="$TMPDIR/bin:$(dirname "$(command -v llvm-ar)"):$PATH"
fi
export KS_FAULT_JOBS="${KS_FAULT_JOBS:-2}"
exec python3 -B svg/oracle/standalone.py "$@"
