#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
target=${CARGO_TARGET_DIR:-}
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
export CARGO_TARGET_DIR="${target:-${CARGO_TARGET_DIR:?}}"
export TMPDIR="$CARGO_TARGET_DIR/ordering"
mkdir -p "$TMPDIR"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_NET_OFFLINE=true
export ORDER_LIB="$TMPDIR"
unset EXACT_APPLE_ORDER_FILE
if [[ ${1:-} != build ]]; then export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?}/rust}"; fi
if [[ $(uname) = Darwin && -z ${AT_SDKROOT:-} ]]; then
    sdk=com.apple.pkg.CLTools_SDK_macOS_LMOS
    location=$(pkgutil --pkg-info "$sdk" | awk '/^location:/ {print $2}') || location=
    sdk_relative=$(pkgutil --files "$sdk" | awk '/SDKs\/MacOSX26[.0-9]*\.sdk$/ && !seen++ {print}') || sdk_relative=
    if [[ -n $sdk_relative && -d "${location%/}/$sdk_relative" ]]; then
        export AT_SDKROOT="${location%/}/$sdk_relative"
    fi
fi
exec python3 -B oracle/check.py "$@"
