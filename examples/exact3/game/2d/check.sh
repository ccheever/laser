#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd)"
case "${1:-check}" in
    build|mutant) unset RUST_TREE ;;
    *) : "${RUST_TREE:?Set RUST_TREE to the pinned Exact3 source root}"
       test -d "$RUST_TREE/game/2d/src"
       export RUST_TREE="$(cd "$RUST_TREE" && pwd)" ;;
esac
export TMPDIR="$(mktemp -d "$CARGO_TARGET_DIR/g2.XXXXXXXX")"
if [[ -n "${BUN:-}" && "${1:-check}" == check ]]; then
    mkdir "$TMPDIR/bin"
    ln -s "$(command -v "$BUN")" "$TMPDIR/bin/bun"
    export PATH="$TMPDIR/bin:$PATH"
fi
cd "$(dirname "$0")"
echo "Logs in $TMPDIR"
python3 oracle/check.py "${1:-check}"
