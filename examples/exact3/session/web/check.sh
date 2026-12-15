#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
    scratch=$(mktemp -d)
    trap 'rm -rf -- "$scratch"' EXIT
    export CARGO_TARGET_DIR="$scratch/target"
fi
mkdir -p "$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
export CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="$CARGO_TARGET_DIR/session-web/tmp"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
case "${1:-}" in
    audit) python3 -B oracle/audit.py ;;
    ""|bench|k-only|trace|harvest) python3 -B oracle/check.py "$@" ;;
    *) echo "usage: ./check.sh [bench|k-only|trace|harvest|audit]" >&2; exit 2 ;;
esac
