#!/bin/sh
set -eu
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
case "${1:-check}" in
    k|replay|sample) ;;
    check|public|integrate|audit|capture|generated|bench|wasm) : "${RUST_TREE:?set RUST_TREE to the Exact3 checkout}" ;;
    *) echo "unknown check mode $1" >&2; exit 2 ;;
esac
export CARGO_PROFILE_RELEASE_LTO=false
export PYTHONDONTWRITEBYTECODE=1
export TMPDIR="$CARGO_TARGET_DIR/ash-tmp"
mkdir -p "$TMPDIR"
exec python3 oracle/check.py "$@"
