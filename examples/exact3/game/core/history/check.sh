#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
export PYTHONDONTWRITEBYTECODE=1
export CARGO_PROFILE_RELEASE_LTO=false
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    CARGO_TARGET_DIR=$(mktemp -d "${TMPDIR:-/tmp}/history.XXXXXXXX")
fi
: "${LASER_CACHE_DIR:=$CARGO_TARGET_DIR/laser-cache}"
mkdir -p "$LASER_CACHE_DIR" "$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd -P)"
export TMPDIR="$CARGO_TARGET_DIR"
case ${1:-check} in
    build|replay) ;;
    *)
        : "${RUST_TREE:=${EXACT3_BASE:-}}"
        : "${RUST_TREE:?point RUST_TREE at the Exact3 checkout}"
        export RUST_TREE="$(cd "$RUST_TREE" && pwd -P)"
        test -f "$RUST_TREE/game/core/Cargo.toml" ;;
esac
exec python3 "$(dirname "$0")/oracle/check.py" "$@"
