#!/usr/bin/env bash
set -euo pipefail
ulimit -c 0
export CARGO_PROFILE_RELEASE_LTO=false
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    export CARGO_TARGET_DIR="$(mktemp -d)"
fi
case "$CARGO_TARGET_DIR" in /*) ;; *) export CARGO_TARGET_DIR="$PWD/$CARGO_TARGET_DIR" ;; esac
export TMPDIR="$CARGO_TARGET_DIR/linux-check"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$TMPDIR/cache}"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
case "${1:-}" in
    standalone|replay|probe) ;;
    *) export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?}}"
       case "$RUST_TREE" in /*) ;; *) export RUST_TREE="$PWD/$RUST_TREE" ;; esac ;;
esac
cd "$(dirname "$0")"
python3 -B oracle/base_check.py
exec python3 -B oracle/check.py "$@"
