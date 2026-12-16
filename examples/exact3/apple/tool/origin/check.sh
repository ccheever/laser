#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
if [[ -n ${LANE_ROOT:-} ]]; then
    # A lead invocation can supply a per-copy Cargo root.
    target=${CARGO_TARGET_DIR:-}
    source "$LANE_ROOT/lane-env.sh"
    if [[ -n $target ]]; then export CARGO_TARGET_DIR="$target"; fi
fi
if [[ ${1:-} != build ]]; then export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?}/rust}"; fi
export ORIGIN_WORK="${AT_WORK:-${CARGO_TARGET_DIR:?}/at_controls}/origin"
mkdir -p "$ORIGIN_WORK"
export TMPDIR="$ORIGIN_WORK" CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
if [[ $(uname) == Darwin && -z ${AT_SDKROOT:-} ]]; then
    sdk=$(xcrun --sdk macosx --show-sdk-path)
    for base in "$(dirname "$sdk")" "$(dirname "$(dirname "$(xcode-select -p)")")/CommandLineTools/SDKs"; do
        if [[ -d "$base/MacOSX26.sdk" ]]; then export AT_SDKROOT="$base/MacOSX26.sdk"; break; fi
    done
    if [[ -z ${AT_SDKROOT:-} ]]; then
        pkg=com.apple.pkg.CLTools_SDK_macOS_LMOS
        location=$(pkgutil --pkg-info "$pkg" | awk '/^location:/ {print $2}')
        export AT_SDKROOT="${location%/}/Library/Developer/CommandLineTools/SDKs/MacOSX26.sdk"
        if [[ ! -d $AT_SDKROOT ]]; then unset AT_SDKROOT; fi
    fi
fi
exec python3 -B oracle/check.py "$@"
