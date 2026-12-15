#!/usr/bin/env bash
set -eo pipefail
if [[ ${1:-check} != build && -z ${RUST_TREE:-} ]]; then
    export RUST_TREE="${EXACT3_BASE:-}"
fi
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(mktemp -d)}"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
set -u
cd "$(dirname "$0")"
export TMPDIR="$CARGO_TARGET_DIR/graph" CARGO_NET_OFFLINE=true
mkdir -p "$TMPDIR"
ulimit -c 0
exec python3 -Bu oracle/check.py "$@"
