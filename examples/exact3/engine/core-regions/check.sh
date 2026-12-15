#!/bin/bash
set -eu
if [[ -n "${LANE_ROOT:-}" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
cd "$(dirname "$0")"
: "${RUST_TREE:?Set RUST_TREE to the pinned Exact3 checkout}"
export TMPDIR="$(dirname "$CARGO_TARGET_DIR")" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR/bin"
if command -v llvm-ar >/dev/null; then
    ln -sf "$(command -v llvm-ar)" "$TMPDIR/bin/ar"
    export PATH="$TMPDIR/bin:$(dirname "$(command -v llvm-ar)"):$PATH"
fi
exec python3 oracle/run.py "$@"
