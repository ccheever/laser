#!/usr/bin/env bash
set -eu
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
# Resolve relative inputs against the invoking directory before changing it.
if [ -z "${CARGO_TARGET_DIR:-}" ]; then
    CARGO_TARGET_DIR="$(mktemp -d)"
    trap 'rm -rf -- "$CARGO_TARGET_DIR"' EXIT
fi
mkdir -p "$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
mkdir -p "$LASER_CACHE_DIR"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd -P)"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
case "${1:-}" in
    build|replay|bench|faults|mutate) ;;
    *)
        : "${RUST_TREE:?provide the Exact3 Rust checkout}"
        test -f "$RUST_TREE/apple/src/snapshot.rs"
        export RUST_TREE="$(cd "$RUST_TREE" && pwd -P)" ;;
esac
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
if [ "${1:-}" = all ]; then
    # Default runs the behavioural seeded faults independently of the
    # per-file sweep ledger, then verifies the recorded sample inputs.
    ./check.sh
    ./check.sh native
    ./check.sh bench
    exit 0
fi
export TMPDIR="$CARGO_TARGET_DIR/apple-snapshot"
case "${1:-}" in
    native|bench|mutate|faults|replay) export TMPDIR="$TMPDIR-$1" ;;
esac
mkdir -p "$TMPDIR"
python3 oracle/check.py "$@"
