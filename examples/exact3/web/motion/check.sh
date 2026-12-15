#!/usr/bin/env bash
set -eu
export CARGO_PROFILE_RELEASE_LTO=false
cd "$(dirname "$0")"
: "${LASER:?set LASER to the pinned compiler}"
if [ "${1:-}" != k ]; then
    export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE to the pinned Exact3 checkout}}"
    : "${RUSTUP_TOOLCHAIN:?select the toolchain pinned by the reference}"
fi
if [ -z "${CARGO_TARGET_DIR:-}" ]; then
    CARGO_TARGET_DIR=$(python3 -B -c 'import tempfile; print(tempfile.mkdtemp(prefix="web-motion-"))')
    export CARGO_TARGET_DIR
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export TMPDIR="$CARGO_TARGET_DIR/wm"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
for base in vendor/base vendor/motion/vendor/base; do
    python3 -B ../../base/refresh.py "$base"
done
for snapshot in ../../base/snapshot/[0-9][0-9][0-9]; do latest="$snapshot"; done
cmp vendor/motion/vendor/base/INDEX.md "$latest/INDEX.md"
echo "vendor/motion/vendor/base/INDEX.md matches ${latest##*/}"
exec python3 -B oracle/check.py "$@"
