#!/bin/bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
here=$(cd "$(dirname "$0")" && pwd -P)
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR=$(realpath "$CARGO_TARGET_DIR") LASER_CACHE_DIR=$(realpath "$LASER_CACHE_DIR")
case ${1:-check} in
  build|replay|extra|folds) ;;
  bench|check|harvest) export RUST_TREE=$(realpath "${RUST_TREE:?}") ;;
  *) exit 2 ;;
esac
export TMPDIR=$(mktemp -d "$CARGO_TARGET_DIR/frames.XXXXXXXX")
cd "$TMPDIR"
echo "$PWD"
python3 -B "$here/oracle/run.py" "${1:-check}"
case ${1:-check} in
  check|harvest) exec python3 -B "$here/oracle/supplement.py" "${1:-check}" ;;
esac
