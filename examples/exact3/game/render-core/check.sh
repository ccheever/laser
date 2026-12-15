#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
work=$(mktemp -d "$CARGO_TARGET_DIR/render.XXXXXXXX")
export TMPDIR="$work"
echo "Build and logs in $work"
mkdir "$work/bin"
if command -v llvm-ar >/dev/null; then ln -s "$(command -v llvm-ar)" "$work/bin/ar"; fi
export PATH="$work/bin:$HOME/.bun-1.4.5/bin:$PATH"
python3 oracle/schedule/check.py "$work" "${1:-check}"
