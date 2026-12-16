#!/bin/sh
set -eu
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
export CARGO_PROFILE_RELEASE_LTO=false
export CARGO_PROFILE_RELEASE_PANIC=unwind
case "${1:-}" in
  k) ;;
  ""|bench|swift)
    RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE to the Exact3 checkout}}"
    export RUST_TREE ;;
  *) echo "usage: ./check.sh [k|bench|swift]" >&2; exit 2 ;;
esac
python3 oracle/required.py
python3 ../../base/refresh.py vendor/base
exec python3 oracle/run.py "$@"
