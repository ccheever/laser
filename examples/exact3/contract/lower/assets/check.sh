#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    export CARGO_TARGET_DIR="$(mktemp -d)"
    echo "Scratch directory $CARGO_TARGET_DIR"
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
case "${1:-}" in
    k-only|replay|mutate) ;;
    *) export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE to the Exact3 checkout}}" ;;
esac
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
