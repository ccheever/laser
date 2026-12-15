#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ "${1:-}" != build && "${1:-}" != audit ]]; then
    export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE to the Exact3 reference}}"
fi
export S="${COL_SCRATCH:-$(mktemp -d)}"
mkdir -p "$S/bin" "$S/native"
export S="$(cd "$S" && pwd -P)"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$S/target}" LASER_CACHE_DIR="${LASER_CACHE_DIR:-$S/cache}"
export TMPDIR="$S" PYTHONDONTWRITEBYTECODE=1
# Older lld cannot read the newest TAPI dialect. Respect an explicit SDK,
# otherwise use the compatibility SDK if supplied with Command Line Tools.
if [[ "$(uname -s)" == Darwin && -z "${SDKROOT:-}" ]]; then
    pkg=com.apple.pkg.CLTools_SDK_macOS_LMOS
    volume=$(pkgutil --pkg-info "$pkg" 2>/dev/null | awk '/^volume: / {print $2}') || volume=
    sdk=$(pkgutil --files "$pkg" 2>/dev/null | awk '/\.sdk$/ && !seen++ {print}') || sdk=
    if [[ -n "$volume" && -n "$sdk" && -d "$volume/$sdk" ]]; then
        export SDKROOT="${volume%/}/$sdk"
    else
        export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
    fi
fi
echo "Outputs in $S"
if [[ "${1:-}" == audit ]]; then shift; exec python3 oracle/audit.py "$@"; fi
if [[ "${1:-}" == extended ]]; then
    python3 oracle/check.py
    exec python3 oracle/extended.py
fi
exec python3 oracle/check.py "$@"
