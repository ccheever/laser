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
if [[ ${1:-} == bench ]]; then exec python3 -B "$(dirname "$0")/oracle/bench.py"; fi
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
