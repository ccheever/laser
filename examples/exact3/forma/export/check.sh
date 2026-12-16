#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
: "${CARGO_TARGET_DIR:?}" "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/forma-export-tmp" PYTHONDONTWRITEBYTECODE=1
export PYTHONPATH="oracle${PYTHONPATH:+:$PYTHONPATH}" CARGO_PROFILE_RELEASE_LTO=off
mkdir -p "$TMPDIR"
case "${1:-}" in
  build) exec python3 export/oracle/standalone.py ;;
  audit) shift; exec python3 export/oracle/sweep.py export "$@" ;;
  *) : "${RUST_TREE:?set RUST_TREE to the pinned Exact3 checkout}"
     exec python3 export/oracle/run.py "$@" ;;
esac
