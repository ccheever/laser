#!/bin/bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd -P)
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
case ${1:-check} in
    check|bench) export RUST_TREE="$(realpath "${RUST_TREE:?}")" ;;
    build) ;;
    *) echo "usage: ./check.sh [build|bench]" >&2; exit 2 ;;
esac
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(realpath "$CARGO_TARGET_DIR")" LASER_CACHE_DIR="$(realpath "$LASER_CACHE_DIR")"
export TMPDIR=$(mktemp -d "$CARGO_TARGET_DIR/reads.XXXXXXXX")
cd "$TMPDIR"
echo "Read check in $PWD"
exec python3 -B "$here/oracle/run.py" "${1:-check}"
