#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ ${KS_JOINED_CHECK:-} == 1 ]]; then
    exec python3 -B tree/oracle/run.py --joined
fi
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
export TMPDIR="$CARGO_TARGET_DIR/ks-tmp" CARGO_PROFILE_RELEASE_LTO=false
mkdir -p "$TMPDIR/bin" "$LASER_CACHE_DIR"
if command -v llvm-ar >/dev/null; then
    ln -sf "$(command -v llvm-ar)" "$TMPDIR/bin/ar"
    export PATH="$TMPDIR/bin:$(dirname "$(command -v llvm-ar)"):$PATH"
fi
exec python3 -B tree/oracle/check_tree.py "$@"
