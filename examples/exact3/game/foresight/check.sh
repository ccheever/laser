#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
case "${1:-}" in
    build|replay|wasm-replay) ;;
    ""|harvest|bench)
        export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE to the pinned Rust checkout}}"
        ;;
    *) echo "usage: ./check.sh [build|replay|wasm-replay|harvest|bench]" >&2; exit 2 ;;
esac
if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
    work="${PORT_WORK:-$(mktemp -d)}"
    export CARGO_TARGET_DIR="$work/cargo"
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export S="${PORT_WORK:-$CARGO_TARGET_DIR/exact3}/foresight"
if [[ -n "${KMUTATE_ROOT:-}" ]]; then export S="$KMUTATE_ROOT/.replay"; fi
mkdir -p "$S"
export S="$(cd "$S" && pwd)"
printf 'Outputs in %s\n' "$S"
export TMPDIR="$S/" PYTHONDONTWRITEBYTECODE=1
if [[ $# == 0 ]]; then
    python3 oracle/check.py
    python3 oracle/adapter/substitutions.py
    exec python3 oracle/sweeps.py
fi
exec python3 oracle/check.py "$@"
