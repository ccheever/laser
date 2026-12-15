#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/web_modes"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_RELEASE_LTO=false
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
# LLVM 21 cannot link against SDK 27's new CPU types.
if [[ $(uname) == Darwin && -z ${SDKROOT:-} ]]; then
    package=com.apple.pkg.CLTools_SDK_macOS_LMOS
    base=$(pkgutil --pkg-info "$package" | awk '/^location:/ {print $2}') || base=
    sdk=$(pkgutil --files "$package" | awk '/SDKs\/MacOSX26[.0-9]*\.sdk$/ && !seen++ {print}') || sdk=
    if [[ -n "$sdk" && -d "$base/$sdk" ]]; then export MODES_SDK="$base/$sdk"; fi
fi
python3 -B ../../base/refresh.py vendor/base
exec python3 -B oracle/check.py "$@"
