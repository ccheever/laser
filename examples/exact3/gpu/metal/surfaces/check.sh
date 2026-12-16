#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
if [[ -z ${RUST_TREE:-} ]]; then
    if [[ -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"
    elif [[ -n ${EXACT3_BASE:-} ]]; then export RUST_TREE="$EXACT3_BASE"
    fi
fi
export PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
export TMPDIR="$CARGO_TARGET_DIR/metal_surfaces"
mkdir -p "$TMPDIR"
cp ../shared/gm_callbacks.lsrk ../native/native_{host,present}.lsrk "$TMPDIR/"
if [[ ${1:-} == fast-* ]]; then exec python3 oracle/fast.py "${1#fast-}"; fi
if [[ $(uname -s) == Darwin && -z ${SDKROOT:-} ]]; then
    pkg=com.apple.pkg.CLTools_macOS_SDK
    volume=$(pkgutil --pkg-info "$pkg" | awk '/^volume: / {print $2}')
    sdkdir=$(pkgutil --files "$pkg" | awk '/CommandLineTools\/SDKs$/ {print}')
    for sdk in "$volume$sdkdir"/MacOSX26.*.sdk; do
        if [[ -d $sdk ]]; then export SDKROOT="$sdk"; fi
    done
fi
if [[ ${1:-} == actions-* ]]; then exec python3 oracle/actions.py "$1"; fi
if [[ ${1:-} == slots-* ]]; then exec python3 oracle/slots.py "$1"; fi
if [[ ${1:-} == view-* ]]; then exec python3 oracle/view.py "$1"; fi
if [[ ${1:-} == integrate ]]; then exec python3 oracle/integrate.py "$@"; fi
if [[ ${1:-} == bench ]]; then
    python3 ../oracle/group.py build
    exec python3 oracle/bench.py
fi
case ${1:-check} in
    check|portable)
        python3 oracle/audit.py vendor
        python3 oracle/fixed.py check
        python3 oracle/audit.py guards
        python3 oracle/api_replay.py
        python3 oracle/slots.py check
        python3 oracle/actions.py check
        python3 oracle/fixed.py bounds
        python3 oracle/sweeps.py
        # The lead stages the group inside a temporary Metal copy, then
        # performs the joint integration itself. Avoid nesting that run.
        if [[ ${1:-check} == check && ${CARGO_TARGET_DIR##*/} != group_surfaces ]]; then
            python3 oracle/integrate.py
        fi
        ;;
    build)
        python3 ../oracle/group.py build
        python3 oracle/slots.py slots-build
        python3 oracle/actions.py actions-build
        cp ../shared.lsrk "$TMPDIR/"
        "$LASER" build "$TMPDIR/gm_view.lsrk" --release --lean --emit-abi "$TMPDIR/abi-view" --static-lib "$TMPDIR/libview.a"
        ;;
    *) exec python3 ../oracle/group.py "$@" ;;
esac
