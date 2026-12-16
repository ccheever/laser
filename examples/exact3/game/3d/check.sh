#!/bin/bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export TMPDIR="$CARGO_TARGET_DIR" PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
# Save the actual compiler once. Each staged group uses its own wrapper.
if [[ -z "${G3_WASM_CLANG:-}" ]]; then
    export G3_WASM_CLANG="${LASER_WASM_CC:-clang}"
fi
export LASER_WASM_CC="$PWD/oracle/wasm-cc.py"
# The bundled lld cannot parse the arm64e.x1 targets in SDK 27.
if [[ $(uname) == Darwin && -z "${SDKROOT:-}" ]]; then
    sdk=$(pkgutil --files com.apple.pkg.CLTools_SDK_macOS_LMOS 2>/dev/null |
        awk '/SDKs\/MacOSX26\.sdk$/ {print "/" $0}' || true)
    if [[ -n "$sdk" && -d "$sdk" ]]; then export SDKROOT="$sdk"; fi
fi
exec python3 -B oracle/check.py "$@"
