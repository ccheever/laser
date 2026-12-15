#!/bin/bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export RUST_TREE="${RUST_TREE:-}"
if [[ -n "$RUST_TREE" ]]; then export RUST_TREE="$(cd "$RUST_TREE" && pwd)"; fi
cd "$(dirname "$0")"
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export TMPDIR="$(mktemp -d "$CARGO_TARGET_DIR/g2.XXXXXXXX")"
mkdir "$TMPDIR/bin"
if command -v llvm-ar >/dev/null; then ln -s "$(command -v llvm-ar)" "$TMPDIR/bin/ar"; fi
export PATH="$TMPDIR/bin:$HOME/.bun-1.4.5/bin:$PATH"
echo "Logs in $TMPDIR"
python3 oracle/check.py "${1:-check}"
