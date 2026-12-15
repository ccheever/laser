#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ "${1:-}" == build || "${1:-}" == replay ]]; then
    # The K-only path needs neither a lane environment nor a Rust checkout.
    export RUST_TREE="${RUST_TREE:-$CARGO_TARGET_DIR/unused}"
else
    export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?set RUST_TREE}/rust}"
fi
export S="${PORT_WORK:-$CARGO_TARGET_DIR/exact3}/${PWD##*/}"
if [[ "${1:-}" == replay ]]; then export S="$PWD/.replay"; fi
mkdir -p "$S"
export TMPDIR="$S/" PYTHONDONTWRITEBYTECODE=1
if [[ "$(uname)" == Darwin && -z "${SDKROOT:-}" ]]; then
    # Old ld64.lld cannot read the latest TAPI targets. Prefer the
    # compatible command-line SDK when installed on this host.
    sdk=$(pkgutil --files com.apple.pkg.CLTools_SDK_macOS_LMOS 2>/dev/null |
        awk '/MacOSX26[.]5[.]sdk$/ {print "/"$0}' || true)
    if [[ -n "$sdk" && -d "$sdk" ]]; then export SDKROOT="$sdk"; fi
fi
exec python3 oracle/check.py "$@"
