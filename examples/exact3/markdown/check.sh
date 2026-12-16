#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd)"
export D="$CARGO_TARGET_DIR/markdown-check" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$D"
export CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="$D"
if [[ "$*" != build ]]; then
    : "${RUST_TREE:?set RUST_TREE to the pinned workspace}"
    R=$(cd "$RUST_TREE" && pwd)
    export R RUST_TREE="$R"
fi
cd "$(dirname "$0")"
case "$*" in
    bench) bash oracle/ref.sh; exec bash oracle/video.sh ;;
    build) python3 oracle/check_shared.py build; exec python3 oracle/run.py build ;;
    shared) exec python3 oracle/check_shared.py check ;;
    "") python3 oracle/check_shared.py check; exec python3 oracle/run.py ;;
    *) echo "usage: ./check.sh [build|shared|bench]" >&2; exit 2 ;;
esac
