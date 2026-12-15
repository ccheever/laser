#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
case "${1:-}" in
    build) ;;
    ''|bench|walk-bench|refresh)
        : "${RUST_TREE:?point RUST_TREE to the pinned Exact3 tree}"
        : "${K_PIN:?set K_PIN to the compiler commit}"
        : "${EXACT3_PIN:?set EXACT3_PIN to the Rust commit}"
        export CARGO_PROFILE_RELEASE_LTO=false
        ;;
    *) echo 'usage: ./check.sh [build|bench|walk-bench|refresh]' >&2; exit 2 ;;
esac
mkdir -p "$CARGO_TARGET_DIR"
export TMPDIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)" PYTHONDONTWRITEBYTECODE=1
export GD_RESULTS="$TMPDIR/geometry-results"
mkdir -p "$GD_RESULTS/oracle/full"
if [[ "${1:-}" == refresh ]]; then
    python3 geometry/oracle/suite.py
else
    python3 geometry/oracle/suite.py "$@"
fi
if [[ "${1:-}" != bench && "${1:-}" != walk-bench ]]; then
    cd geometry
    exec python3 oracle/full/check.py "$@"
fi
