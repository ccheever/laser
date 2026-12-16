#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
export PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
export TMPDIR="$CARGO_TARGET_DIR/metal_surfaces"
mkdir -p "$TMPDIR"
cp ../shared/gm_callbacks.lsrk ../native/native_{host,present}.lsrk "$TMPDIR/"
if [[ $(uname -s) == Darwin && -z ${SDKROOT:-} ]]; then
    pkg=com.apple.pkg.CLTools_macOS_SDK
    volume=$(pkgutil --pkg-info "$pkg" | awk '/^volume: / {print $2}')
    sdkdir=$(pkgutil --files "$pkg" | awk '/CommandLineTools\/SDKs$/ {print}')
    for sdk in "$volume$sdkdir"/MacOSX26.*.sdk; do
        if [[ -d $sdk ]]; then export SDKROOT="$sdk"; fi
    done
fi
if [[ ${1:-} == view-* ]]; then exec python3 oracle/view.py "$1"; fi
if [[ ${1:-} == integrate ]]; then exec python3 oracle/integrate.py "$@"; fi
if [[ ${1:-} == bench ]]; then
    python3 ../oracle/group.py build
    exec python3 oracle/bench.py
fi
exec python3 ../oracle/group.py "$@"
