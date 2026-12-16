#!/usr/bin/env bash
set -eu
unset PYTHONOPTIMIZE
cd "$(dirname "$0")"
case "${1:-}" in
  replay|k-only) unset RUST_TREE EXACT3_BASE ;;
  *) export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE}}" ;;
esac
exec python3 -B oracle/run.py "$@"
