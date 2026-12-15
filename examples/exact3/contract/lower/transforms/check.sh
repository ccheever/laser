#!/usr/bin/env bash
set -eu
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    export CARGO_TARGET_DIR="$(python3 -B -c 'import tempfile; print(tempfile.mkdtemp(prefix="transforms-"))')"
fi
mkdir -p "$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
case "${1:-}" in
    k|replay) ;;
    ""|bench|record) export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?}}" ;;
    *) echo "usage: ./check.sh [k|replay|bench|record]" >&2; exit 2 ;;
esac
if [[ ${1:-} == bench ]]; then
    export CARGO_PROFILE_RELEASE_LTO=false
    exec python3 -B "$(dirname "$0")/oracle/bench.py"
fi
# Keep test assertions and avoid writing debug symbols for both scratch copies.
export CARGO_PROFILE_TEST_DEBUG="${CARGO_PROFILE_TEST_DEBUG:-0}"
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
