#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
    CARGO_TARGET_DIR="$(python3 -c 'import tempfile; print(tempfile.mkdtemp(prefix="webstyles-"))')"
    export CARGO_TARGET_DIR
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
case "${1:-check}" in
    k|wasm|mutations) ;;
    *) export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?}}" ;;
esac
export CARGO_PROFILE_RELEASE_LTO=false CARGO_NET_OFFLINE=true TMPDIR="$CARGO_TARGET_DIR/webstyles" CARGO_PROFILE_TEST_DEBUG=0 RUST_TEST_THREADS=2
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
python3 -B oracle/check.py "$@"
