#!/usr/bin/env bash
set -eu
export CARGO_PROFILE_RELEASE_LTO=false
: "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR outside the checkout}"
: "${LASER:?set LASER}"
case "${1:-}" in
    replay|build) ;;
    *) export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE or EXACT3_BASE}}" ;;
esac
cd "$(dirname "$0")"
case "${1:-}" in
    ""|isolated|integrate)
        python3 -B oracle/check.py "$@"
        exec python3 -B oracle/audit.py "$@" ;;
    build|record|metadata|replay|bench) exec python3 -B oracle/check.py "$@" ;;
    *) echo "unknown mode $1" >&2; exit 2 ;;
esac
