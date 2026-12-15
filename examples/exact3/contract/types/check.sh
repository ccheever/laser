#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} && -z ${RUST_TREE:-} ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="$LANE_ROOT/rust"
fi
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/contract-types-proof" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR/bin"
if command -v llvm-ar >/dev/null; then
    ln -sf "$(command -v llvm-ar)" "$TMPDIR/bin/ar"
    export PATH="$TMPDIR/bin:$(dirname "$(command -v llvm-ar)"):$PATH"
fi
exec python3 -u oracle/run.py "$@"
