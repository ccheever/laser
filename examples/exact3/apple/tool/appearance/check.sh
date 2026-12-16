#!/usr/bin/env bash
set -euo pipefail
# Resolve caller-relative tools and trees before entering the archived group.
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
if [[ ${1:-} != build ]]; then : "${RUST_TREE:?}"; fi
for key in LASER LASER_LEAN_CHECK CARGO_TARGET_DIR LASER_CACHE_DIR RUST_TREE; do
    value=${!key:-}
    if [[ -n $value && $value != /* ]]; then export "$key=$PWD/$value"; fi
done
cd "$(dirname "$0")"
export AT_WORK="$CARGO_TARGET_DIR/appearance"
export TMPDIR="$AT_WORK/tmp" CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0
export CLANG_MODULE_CACHE_PATH="$AT_WORK/clang-cache" SWIFT_MODULECACHE_PATH="$AT_WORK/swift-cache"
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py "$@"
