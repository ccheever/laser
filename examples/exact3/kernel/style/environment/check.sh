#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $# == 0 ]]; then python3 -B environment/oracle/sweep_state.py; fi
if [[ ${KS_JOINED_CHECK:-} == 1 ]]; then
    exec python3 -B environment/oracle/run.py --joined
fi
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
export TMPDIR="$CARGO_TARGET_DIR/environment-tmp"
mkdir -p "$TMPDIR/bin" "$LASER_CACHE_DIR"
if command -v llvm-ar >/dev/null; then
    ln -sf "$(command -v llvm-ar)" "$TMPDIR/bin/ar"
    export PATH="$TMPDIR/bin:$(dirname "$(command -v llvm-ar)"):$PATH"
fi
if [[ ${1:-} != dependent ]]; then python3 -B environment/oracle/standalone.py "$@"; fi
if [[ $# == 0 || ${1:-} == dependent ]]; then python3 -B environment/oracle/dependent.py; fi
