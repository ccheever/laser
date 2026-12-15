#!/bin/sh
set -eu
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
case "${1:-all}" in
    build|replay) ;;
    all|bench)
        export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?Set RUST_TREE to the pinned reference}}"
        ;;
    *) echo "usage: ./check.sh [all|build|replay|bench]" >&2; exit 2 ;;
esac
exec python3 -u oracle/check.py "$@"
