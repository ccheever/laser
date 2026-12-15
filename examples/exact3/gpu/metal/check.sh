#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
export PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export GM_WORK="$(cd "$CARGO_TARGET_DIR" && pwd)/metal_reports"
mkdir -p "$GM_WORK"
export TMPDIR="$GM_WORK"
# Use the installed SDK compatible with the Laser linker's stub reader.
if [[ $(uname -s) == Darwin && -z ${SDKROOT:-} ]]; then
    pkg=com.apple.pkg.CLTools_macOS_SDK
    volume=$(pkgutil --pkg-info "$pkg" | awk '/^volume: / {print $2}')
    sdkdir=$(pkgutil --files "$pkg" | awk '/CommandLineTools\/SDKs$/ {print}')
    if [[ -n $volume && -n $sdkdir ]]; then
        for sdk in "$volume$sdkdir"/MacOSX26.*.sdk; do
            if [[ -d $sdk ]]; then export SDKROOT="$sdk"; fi
        done
    fi
fi
exec python3 oracle/check.py "$@"
