#!/usr/bin/env bash
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1
# Deliberately skipped extern calls can abort a negative test binary.
ulimit -c 0
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
    CARGO_TARGET_DIR=$(mktemp -d)
    printf 'Temporary build directory %s\n' "$CARGO_TARGET_DIR"
fi
mkdir -p "$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export TMPDIR="$CARGO_TARGET_DIR/game_web"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
case "${1:-}" in
    k|audit) ;;
    ""|bench)
        export RUST_TREE="$(cd "${RUST_TREE:-${EXACT3_BASE:?}}" && pwd -P)"
        ;;
    *) echo 'usage: check.sh [k|bench|audit]' >&2; exit 2 ;;
esac
cd "$(dirname "$0")"
if [[ ${1:-} == audit ]]; then
    bash oracle/audit.sh
    exec python3 -B oracle/review.py
fi
exec python3 -u oracle/check.py "$@"
