#!/usr/bin/env bash
# Runs from any checkout. Tools and trees come from the environment:
# LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN, RUST_TREE (the Exact3 tree
# at EXACT3_PIN), CARGO_TARGET_DIR and LASER_CACHE_DIR.
set -euo pipefail
: "${LASER:?set LASER}" "${K_PIN:?set K_PIN}" "${EXACT3_PIN:?set EXACT3_PIN}"
: "${RUST_TREE:?set RUST_TREE to the Exact3 tree at EXACT3_PIN}" "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR}"
cd "$(dirname "$0")"
# Unix sockets in the integration tests need a short directory.
export DIAG_SHORT_TMPDIR="${DIAG_SHORT_TMPDIR:-${TMPDIR:-/tmp}}"
export TMPDIR="$CARGO_TARGET_DIR/diagnostics"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export CARGO_PROFILE_RELEASE_LTO=false
mkdir -p "$TMPDIR"
# Older native test linkers cannot parse the macOS 27 SDK stubs.
if [[ $(uname) == Darwin ]]; then
    sdk=com.apple.pkg.CLTools_SDK_macOS_LMOS
    location=$(pkgutil --pkg-info "$sdk" | awk '/^location:/ {print $2}') || location=
    sdk_relative=$(pkgutil --files "$sdk" | awk '/SDKs\/MacOSX26[.0-9]*\.sdk$/ && !seen++ {print}') || sdk_relative=
    if [[ -n $sdk_relative && -d "${location%/}/$sdk_relative" ]]; then
        export AT_SDKROOT="${location%/}/$sdk_relative"
    fi
fi
exec python3 -B oracle/check.py "$@"
