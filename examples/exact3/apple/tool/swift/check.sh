#!/usr/bin/env bash
set -euo pipefail
target=${CARGO_TARGET_DIR:-}
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
cd "$(dirname "$0")"
export CARGO_TARGET_DIR="${target:-${CARGO_TARGET_DIR:?}}"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-}/rust}"
export TMPDIR="$CARGO_TARGET_DIR/swift"
mkdir -p "$TMPDIR"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export CLANG_MODULE_CACHE_PATH="$TMPDIR/clang" SWIFT_MODULECACHE_PATH="$TMPDIR/swiftcache"
# Use the same SDK selection as the lead for native Laser tests.
if [[ $(uname) == Darwin && -z ${AT_SDKROOT:-} ]]; then
    sdk=com.apple.pkg.CLTools_SDK_macOS_LMOS
    location=$(pkgutil --pkg-info "$sdk" | awk '/^location:/ {print $2}') || location=
    relative=$(pkgutil --files "$sdk" | awk '/SDKs\/MacOSX26[.0-9]*\.sdk$/ && !seen++ {print}') || relative=
    if [[ -n $relative && -d "${location%/}/$relative" ]]; then
        export AT_SDKROOT="${location%/}/$relative"
    fi
fi
exec python3 -B oracle/check.py "$@"
