#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
cd "$(dirname "$0")"
if [[ ${1:-} != build ]]; then
    export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?}/rust}"
fi
export AT_WORK="${AT_WORK:-${CARGO_TARGET_DIR:?}/at_controls}"
# Cargo can retain env!("CARGO_MANIFEST_DIR") from another checkout.
export CARGO_TARGET_DIR="$AT_WORK/cargo"
export TMPDIR="$AT_WORK" CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
mkdir -p "$AT_WORK"
# LLD 21 cannot parse the arm64e.x1 targets in the macOS 27 SDK.
if [[ $(uname) == Darwin ]]; then
    sdk=com.apple.pkg.CLTools_SDK_macOS_LMOS
    location=$(pkgutil --pkg-info "$sdk" | awk '/^location:/ {print $2}') || location=
    path=$(pkgutil --files "$sdk" | awk '/SDKs\/MacOSX26[.0-9]*\.sdk$/ && !seen++ {print}') || path=
    if [[ -n $path && -d "${location%/}/$path" ]]; then
        export AT_SDKROOT="${location%/}/$path"
    fi
fi
exec python3 -B oracle/combined.py "$@"
