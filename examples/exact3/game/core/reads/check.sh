#!/bin/bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd -P)
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
case ${1:-check} in
    check|bench) RUST_TREE=$(cd "${RUST_TREE:?}" && pwd -P)
        export RUST_TREE ;;
    build) ;;
    *) echo "usage: ./check.sh [build|bench]" >&2; exit 2 ;;
esac
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd -P)
LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd -P)
LASER=$(command -v "$LASER")
LASER_LEAN_CHECK=$(command -v "$LASER_LEAN_CHECK")
export CARGO_TARGET_DIR LASER_CACHE_DIR LASER LASER_LEAN_CHECK CARGO_PROFILE_RELEASE_LTO=false
TMPDIR=$(mktemp -d "$CARGO_TARGET_DIR/reads.XXXXXXXX")
export TMPDIR
cd "$TMPDIR"
echo "Read check in $PWD"
exec python3 -B "$here/oracle/run.py" "${1:-check}"
