#!/bin/zsh
set -eu
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
cd "${0:A:h}/.."
export PYTHONDONTWRITEBYTECODE=1 TMPDIR="$CARGO_TARGET_DIR/forma-edit-tmp"
mkdir -p "$TMPDIR"
# The SDK 27 TAPI stubs require a newer linker than the installed lld.
if [[ $OSTYPE == darwin* && -z ${SDKROOT:-} ]]; then
    pkg=com.apple.pkg.CLTools_macOS_SDK
    volume=$(pkgutil --pkg-info "$pkg" | awk '/^volume: / {print $2}')
    sdkdir=$(pkgutil --files "$pkg" | awk '/CommandLineTools\/SDKs$/ {print}')
    for sdk in "$volume$sdkdir"/MacOSX26.*.sdk(N); do export SDKROOT="$sdk"; done
fi
if [[ "${1:-}" == audit ]]; then shift; exec python3 edit/oracle/edit_audit.py "$@"; fi
exec python3 edit/oracle/check_edit.py "$@"
