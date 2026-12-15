#!/usr/bin/env bash
set -eo pipefail
set -u
cd "$(dirname "$0")"
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    export CARGO_TARGET_DIR="$(python3 -c 'import tempfile; print(tempfile.mkdtemp(prefix="scene."))')"
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
if [[ ${1:-check} != build && ${1:-check} != mutate && -z ${RUST_TREE:-} ]]; then
    export RUST_TREE="${EXACT3_BASE:?set RUST_TREE to the pinned Rust checkout}"
fi
export TMPDIR="$CARGO_TARGET_DIR/scene" CARGO_NET_OFFLINE=true
mkdir -p "$TMPDIR/tool-bin"
# Laser uses ar rcsD. Expose LLVM's archiver under that name for Apple hosts too.
ln -sf "$(command -v llvm-ar)" "$TMPDIR/tool-bin/ar"
export PATH="$TMPDIR/tool-bin:$PATH"
ulimit -c 0
exec python3 -Bu oracle/check.py "$@"
