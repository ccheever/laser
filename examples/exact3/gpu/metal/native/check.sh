#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
export PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
mkdir -p "$CARGO_TARGET_DIR/metal_native"
export GM_NATIVE="$(cd "$CARGO_TARGET_DIR/metal_native" && pwd)"
export TMPDIR="$GM_NATIVE"
if [[ $(uname -s) == Darwin && -z ${SDKROOT:-} ]]; then
    pkg=com.apple.pkg.CLTools_macOS_SDK
    volume=$(pkgutil --pkg-info "$pkg" | awk '/^volume: / {print $2}')
    sdkdir=$(pkgutil --files "$pkg" | awk '/CommandLineTools\/SDKs$/ {print}')
    for sdk in "$volume$sdkdir"/MacOSX26.*.sdk; do
        if [[ -d $sdk ]]; then export SDKROOT="$sdk"; fi
    done
fi
exec python3 oracle/check.py "$@"
