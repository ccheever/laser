#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    export CARGO_TARGET_DIR="$(mktemp -d)"
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
case ${1:-} in
    replay|mutate|seeds|plan) unset RUST_TREE ;;
    *) export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE or EXACT3_BASE}}" ;;
esac
export PYTHONDONTWRITEBYTECODE=1
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd)"
export TMPDIR="$CARGO_TARGET_DIR/engine-origin"
if [[ ${1:-} == linked ]]; then
    if [[ ! -f "$TMPDIR/evidence.json" || ! -f "$TMPDIR/observer-endpoints.log" || ! -f "$TMPDIR/unmodified.log" ]]; then
        "$0"
    fi
    export TMPDIR="$TMPDIR/linked"
fi
mkdir -p "$TMPDIR"
if [[ -n ${RUST_TREE:-} ]]; then export RUST_TREE="$(cd "$RUST_TREE" && pwd)"; fi
cd "$(dirname "$0")"
if [[ ${1:-} == controls || ${1:-} == all ]]; then
    python3 -u oracle/controls.py
    if [[ $1 == controls ]]; then exit 0; fi
    python3 -u oracle/check.py all
    ./check.sh linked
    ./check.sh bench | tee "$TMPDIR/field-current.csv"
    exit 0
fi
exec python3 -u oracle/check.py "$@"
