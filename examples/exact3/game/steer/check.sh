#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
case "${1:-}" in
    build|replay|wasm-replay) ;;
    ""|harvest|bench) : "${RUST_TREE:?set RUST_TREE to the pinned Rust checkout}" ;;
    *) echo "usage: ./check.sh [build|replay|wasm-replay|harvest|bench]" >&2; exit 2 ;;
esac
export S="${PORT_WORK:-$CARGO_TARGET_DIR/exact3}/${PWD##*/}"
if [[ -n "${KMUTATE_ROOT:-}" ]]; then export S="$KMUTATE_ROOT/.replay"; fi
mkdir -p "$S"
export TMPDIR="$S/" PYTHONDONTWRITEBYTECODE=1
exec python3 oracle/check.py "$@"
