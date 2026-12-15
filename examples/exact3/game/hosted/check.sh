#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    CARGO_TARGET_DIR=$(mktemp -d)
    export CARGO_TARGET_DIR
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
if [[ ${1:-check} == check || ${1:-check} == bench ]]; then
    export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?Set RUST_TREE to the pinned Exact3 checkout}}"
fi
source oracle/sdk.sh
exec python3 -B oracle/check.py "$@"
