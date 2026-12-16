#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${EXACT3_PIN:?}"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?}/rust}"
if [[ -n ${LANE_ROOT:-} ]]; then
    export DIST_SHORT_TMP="${DIST_SHORT_TMP:-$LANE_ROOT/scratch}"
else
    export DIST_SHORT_TMP="${DIST_SHORT_TMP:-${TMPDIR:-$CARGO_TARGET_DIR}}"
fi
export TMPDIR="$CARGO_TARGET_DIR/distribution" CARGO_NET_OFFLINE=true
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false
mkdir -p "$TMPDIR"
if [[ $(uname) == Darwin && -z ${AT_SDKROOT:-} ]]; then
    sdk=com.apple.pkg.CLTools_SDK_macOS_LMOS
    location=$(pkgutil --pkg-info "$sdk" | awk '/^location:/ {print $2}') || location=
    rel=$(pkgutil --files "$sdk" | awk '/SDKs\/MacOSX26[.0-9]*\.sdk$/ && !seen++ {print}') || rel=
    if [[ -n $rel && -d "${location%/}/$rel" ]]; then export AT_SDKROOT="${location%/}/$rel"; fi
fi
exec python3 -B oracle/check.py "$@"
