#!/usr/bin/env bash
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ -z "${RUST_TREE:-}" && -n "${LANE_ROOT:-}" ]]; then
    export RUST_TREE="$LANE_ROOT/rust"
fi
if [[ -z "${RUST_TREE:-}" && -n "${EXACT3_BASE:-}" ]]; then
    export RUST_TREE="$EXACT3_BASE"
fi
if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
    CARGO_TARGET_DIR="$(mktemp -d "${TMPDIR:-/tmp}/layout-block.XXXXXXXX")"
    export CARGO_TARGET_DIR
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export TMPDIR="${BLOCK_TARGET_DIR:-$CARGO_TARGET_DIR}/layout-block-flow" CARGO_NET_OFFLINE=true
export PYTHONDONTWRITEBYTECODE=1 PYTHONNOUSERSITE=1
mkdir -p "$TMPDIR/bin"
if command -v llvm-ar >/dev/null; then
    ln -sf "$(command -v llvm-ar)" "$TMPDIR/bin/ar"
fi
export PATH="$TMPDIR/bin:$PATH"
case "${1:-check}" in
    check|replay) exec python3 -Bu "flow/oracle/run_flow.py" "${1:-check}" ;;
    mutate) exec python3 -Bu flow/oracle/mutation.py ;;
    *) echo "usage: ./check.sh [replay|mutate]" >&2; exit 2 ;;
esac
