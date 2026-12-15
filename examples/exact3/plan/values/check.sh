#!/usr/bin/env bash
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh" || exit 1
fi
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?set RUST_TREE}/rust}"
export TMPDIR="$CARGO_TARGET_DIR/plan-values-scratch" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR/bin"
if command -v llvm-ar >/dev/null; then
    ln -sf "$(command -v llvm-ar)" "$TMPDIR/bin/ar"
    export PATH="$TMPDIR/bin:$PATH"
fi
cd "$RUST_TREE"
export PLAN_RUSTC="$(rustup which rustc)"
exec python3 "$here/oracle/check.py" "$@"
