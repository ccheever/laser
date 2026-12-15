#!/usr/bin/env bash
set -eo pipefail
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -u
cd "$(dirname "$0")/.."
export PYTHONDONTWRITEBYTECODE=1 TMPDIR="$CARGO_TARGET_DIR/forma-edit-tmp"
mkdir -p "$TMPDIR"
# Test the installed linker against the SDK stubs. Respect an explicit SDK.
if [[ "$OSTYPE" == darwin* && -z "${SDKROOT:-}" ]] && command -v ld64.lld >/dev/null; then
    pkg=com.apple.pkg.CLTools_macOS_SDK
    if volume=$(pkgutil --pkg-info "$pkg" | awk '/^volume: / {print $2}'); then
        sdkdir=$(pkgutil --files "$pkg" | awk '/CommandLineTools\/SDKs$/ {print}')
        for sdk in "$(xcrun --sdk macosx --show-sdk-path)" "$volume$sdkdir"/MacOSX*.sdk; do
            [[ -d "$sdk" ]] || continue
            if ld64.lld -arch "$(uname -m)" -platform_version macos 11 11 -syslibroot "$sdk" \
                -dylib -lSystem -lm -o "$TMPDIR/link-$$.dylib" >/dev/null 2>&1; then
                rm -f "$TMPDIR/link-$$.dylib"
                export SDKROOT="$sdk"
                break
            fi
        done
    fi
fi
if [[ "${1:-}" == compile ]]; then exec python3 edit/oracle/standalone.py; fi
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE}}"
if [[ "${1:-}" == audit ]]; then shift; exec python3 edit/oracle/edit_audit.py "$@"; fi
exec python3 edit/oracle/check_edit.py "$@"
