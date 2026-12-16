#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export CARGO_PROFILE_RELEASE_LTO=false
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
export TMPDIR="$CARGO_TARGET_DIR/packages"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
mkdir -p "$TMPDIR"
# Older native test linkers cannot parse the macOS 27 SDK stubs.
if [[ $(uname) == Darwin && -z ${AT_SDKROOT:-} ]]; then
    sdk=com.apple.pkg.CLTools_SDK_macOS_LMOS
    location=$(pkgutil --pkg-info "$sdk" | awk '/^location:/ {print $2}') || location=
    sdk_relative=$(pkgutil --files "$sdk" | awk '/SDKs\/MacOSX26[.0-9]*\.sdk$/ && !seen++ {print}') || sdk_relative=
    if [[ -n $sdk_relative && -d "${location%/}/$sdk_relative" ]]; then
        export AT_SDKROOT="${location%/}/$sdk_relative"
    fi
fi
if [[ ${1:-} == extended ]]; then
    shift
    if [[ ${1:-} == ratchet ]]; then
        exec python3 -B oracle/ratchet.py
    fi
    if [[ ${1:-} == stock ]]; then
        shift
        exec python3 -B oracle/stock.py "$@"
    fi
    exec python3 -B oracle/extended.py "$@"
fi
exec python3 -B oracle/check.py "$@"
