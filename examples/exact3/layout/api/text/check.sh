#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ ${1:-} != build ]]; then
    : "${RUST_TREE:?Set RUST_TREE to the pinned Exact3 checkout}"
fi
export TMPDIR="$CARGO_TARGET_DIR/text" CARGO_NET_OFFLINE=true
mkdir -p "$TMPDIR"
ulimit -c 0
exec python3 -Bu oracle/gate.py "$@"
