#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
export PYTHONDONTWRITEBYTECODE=1
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export S="$(cd "$CARGO_TARGET_DIR" && pwd)/vulkan_core"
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
# The fleet builds only the production graph, without an Exact3 checkout.
if [[ ${1:-} == build ]]; then
    exec python3 oracle/combined.py build
fi
python3 oracle/inventory.py
case "${1:-check}" in
    check)
        python3 oracle/test_fault_run.py
        python3 oracle/combined.py check
        python3 oracle/wasm_replay.py
        python3 oracle/seams.py
        python3 oracle/row_arrays.py
        python3 oracle/targeted.py --staged
        exec python3 oracle/linked.py ;;
    targeted) exec python3 oracle/targeted.py ;;
    rows) exec python3 oracle/row_arrays.py ;;
    joined|seams)
        python3 oracle/combined.py joined
        python3 oracle/row_arrays.py
        exec python3 oracle/seams.py ;;
    linked)
        python3 oracle/combined.py joined
        exec python3 oracle/linked.py ;;
    *) exec python3 oracle/check.py "$@" ;;
esac
