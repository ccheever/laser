#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1
mkdir -p "$LASER_CACHE_DIR" "$CARGO_TARGET_DIR"
export TMPDIR="$(mktemp -d "$CARGO_TARGET_DIR/rcstorage.XXXXXXXX")"
mkdir "$TMPDIR/bin"
if command -v llvm-ar >/dev/null; then ln -s "$(command -v llvm-ar)" "$TMPDIR/bin/ar"; fi
export PATH="$TMPDIR/bin:$PATH"
python3 oracle/run.py "$TMPDIR" "${1:-check}"
