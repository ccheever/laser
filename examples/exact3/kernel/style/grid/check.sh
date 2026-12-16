#!/bin/bash
set -eu
cd "$(dirname "$0")/.."
if [[ ${KS_JOINED_CHECK:-} == 1 ]]; then
    exec python3 -B grid/oracle/run.py --joined
fi
if [[ ${1:-} == joined ]]; then
    shift
    export KS_GROUP=grid
    exec ./check.sh "$@"
fi
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
: "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}" "${LASER:?}" "${LASER_LEAN_CHECK:?}"
export K_PIN="${LASER_PIN:-${K_PIN:?}}"
export TMPDIR="$CARGO_TARGET_DIR/grid-tmp"
mkdir -p "$TMPDIR/bin" "$LASER_CACHE_DIR"
if command -v llvm-ar >/dev/null; then
    archive_tool=$(command -v llvm-ar)
    ln -sf "$archive_tool" "$TMPDIR/bin/ar"
    export PATH="$TMPDIR/bin:$(dirname "$archive_tool"):$PATH"
fi
exec python3 -B grid/oracle/audit.py "$@"
