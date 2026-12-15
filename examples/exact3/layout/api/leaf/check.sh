#!/usr/bin/env bash
set -euo pipefail
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:?}"
if [[ ${1:-} != build ]]; then
    : "${RUST_TREE:?set RUST_TREE to the pinned Rust workspace}"
fi
cd "$(dirname "$0")"
export TMPDIR="$CARGO_TARGET_DIR/leaf" CARGO_NET_OFFLINE=true
mkdir -p "$TMPDIR"
ulimit -c 0
exec python3 -Bu oracle/check.py "$@"
