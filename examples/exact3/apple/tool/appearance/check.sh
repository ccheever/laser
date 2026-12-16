#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
target=${CARGO_TARGET_DIR:-}
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
export CARGO_TARGET_DIR="${target:-$CARGO_TARGET_DIR}"
export AT_WORK="$CARGO_TARGET_DIR/appearance"
export TMPDIR="$AT_WORK/tmp" CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-}/rust}"
export CLANG_MODULE_CACHE_PATH="$AT_WORK/clang-cache" SWIFT_MODULECACHE_PATH="$AT_WORK/swift-cache"
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py "$@"
