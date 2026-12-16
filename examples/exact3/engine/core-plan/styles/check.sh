#!/bin/sh
set -eu
cd "$(dirname "$0")"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(mktemp -d)}"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export CARGO_PROFILE_RELEASE_LTO=false
case "${1:-}" in
  build|replay) ;;
  *) export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE}}" ;;
esac
if [ "$#" -eq 0 ]; then
  python3 -B oracle/check.py differential
  python3 -B oracle/check.py probes
  python3 -B oracle/check.py integration
  exec python3 -B oracle/results.py
fi
exec python3 -B oracle/check.py "$@"
