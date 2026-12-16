#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
export PYTHONDONTWRITEBYTECODE=1
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export S="$(cd "$CARGO_TARGET_DIR" && pwd)/vulkan_adapter"
mkdir -p "$S"
export TMPDIR="$S"
# ld64.lld cannot read the arm64e.x1 stubs in SDK 27. Honor explicit SDKs.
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
python3 ../oracle/group.py "$@"
if [[ ${1:-check} == check ]]; then python3 oracle/native.py; fi
if [[ ${1:-check} == check ]]; then python3 oracle/runtime.py; fi
if [[ ${1:-check} == check ]]; then python3 oracle/driver.py; fi
if [[ ${1:-check} == check ]]; then
    python3 oracle/driver.py rules
    python3 oracle/driver.py lifetime
    python3 oracle/driver.py probe
fi
