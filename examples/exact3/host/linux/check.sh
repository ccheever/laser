#!/usr/bin/env bash
set -euo pipefail
ulimit -c 0
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}"
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    export CARGO_TARGET_DIR="$(mktemp -d)"
fi
case "$CARGO_TARGET_DIR" in /*) ;; *) export CARGO_TARGET_DIR="$PWD/$CARGO_TARGET_DIR" ;; esac
export TMPDIR="$CARGO_TARGET_DIR/linux-check"
mkdir -p "$TMPDIR"
case "${1:-}" in
    standalone|replay|probe) ;;
    *) export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?}}"
       case "$RUST_TREE" in /*) ;; *) export RUST_TREE="$PWD/$RUST_TREE" ;; esac ;;
esac
cd "$(dirname "$0")"
exec python3 -B oracle/check.py "$@"
