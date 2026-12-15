#!/usr/bin/env sh
set -eu
: "${LASER:?Set LASER to the K compiler}"
: "${LASER_LEAN_CHECK:?Set LASER_LEAN_CHECK to the Lean checker}"
: "${CARGO_TARGET_DIR:?Set a private build directory}"
: "${LASER_CACHE_DIR:?Set a private compiler cache}"
if [ -z "${K_PIN:-${LASER_PIN:-}}" ]; then
    echo "Set K_PIN or LASER_PIN for this compiler" >&2
    exit 2
fi
case "${1:-}" in
    k) ;;
    ""|bench) : "${RUST_TREE:?Set RUST_TREE to the pinned Exact3 checkout}" ;;
    *) echo 'usage: ./check.sh [k|bench]' >&2; exit 2 ;;
esac
export PYTHONDONTWRITEBYTECODE=1
exec python3 "$(dirname "$0")/oracle/run.py" "$@"
