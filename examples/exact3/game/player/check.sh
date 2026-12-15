#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
if [[ ${1:-} != build && ${1:-} != replay && ${1:-} != mutant ]]; then : "${RUST_TREE:?set RUST_TREE to the pinned Exact3 tree}"; fi
export S="$CARGO_TARGET_DIR/exact3/${PWD##*/}"
mkdir -p "$S"
if [[ $(uname -s) == Darwin && -z ${SDKROOT:-} ]]; then
    # The pinned linker cannot parse arm64e.x1 in newer SDK stubs.
    sdk=$(pkgutil --files com.apple.pkg.CLTools_SDK_macOS_LMOS 2>/dev/null |
        awk '/MacOSX26[.][0-9]+[.]sdk$/ {print; exit}' || true)
    if [[ -n $sdk && -d /$sdk ]]; then export SDKROOT="/$sdk"
    else export SDKROOT="$(xcrun --show-sdk-path)"
    fi
fi
export TMPDIR="$S/" PYTHONDONTWRITEBYTECODE=1
exec python3 oracle/check.py "$@"
